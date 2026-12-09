use std::fs::File;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, kill_process_group};
use signal_hook::consts::{SIGINT, SIGPIPE, SIGTERM};

use super::protocol::{Stop, reader_gone};

const POLL: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Interrupt {
    Int,
    Term,
    Pipe,
}

impl Interrupt {
    pub fn name(self) -> &'static str {
        match self {
            Interrupt::Int => "SIGINT",
            Interrupt::Term => "SIGTERM",
            Interrupt::Pipe => "SIGPIPE",
        }
    }

    pub fn exit_code(self) -> u8 {
        let signal = match self {
            Interrupt::Int => SIGINT,
            Interrupt::Term => SIGTERM,
            Interrupt::Pipe => SIGPIPE,
        };

        128 + signal as u8
    }

    fn for_children(self) -> Signal {
        match self {
            Interrupt::Int => Signal::INT,
            Interrupt::Term | Interrupt::Pipe => Signal::TERM,
        }
    }
}

pub struct Signals {
    interrupt: Arc<AtomicBool>,
    terminate: Arc<AtomicBool>,
}

impl Signals {
    pub fn listen() -> std::io::Result<Self> {
        let signals = Self {
            interrupt: Arc::new(AtomicBool::new(false)),
            terminate: Arc::new(AtomicBool::new(false)),
        };
        signal_hook::flag::register(SIGINT, Arc::clone(&signals.interrupt))?;
        signal_hook::flag::register(SIGTERM, Arc::clone(&signals.terminate))?;

        Ok(signals)
    }

    pub fn received(&self) -> Option<Interrupt> {
        if self.interrupt.load(Ordering::SeqCst) {
            return Some(Interrupt::Int);
        }
        if self.terminate.load(Ordering::SeqCst) {
            return Some(Interrupt::Term);
        }
        if reader_gone() {
            return Some(Interrupt::Pipe);
        }

        None
    }

    pub fn check(&self) -> Result<(), Stop> {
        match self.received() {
            Some(interrupt) => Err(Stop::Interrupted(interrupt)),
            None => Ok(()),
        }
    }
}

pub struct Running {
    child: Child,
    ended: bool,
}

impl Running {
    pub fn start(mut command: Command, log: &Path) -> Result<Self, Stop> {
        let program = command.get_program().to_string_lossy().to_string();
        let output = File::create(log).map_err(|error| {
            Stop::failed(format!("cannot write {}", log.display()), error.to_string())
        })?;
        let errors = output.try_clone().map_err(|error| {
            Stop::failed(format!("cannot write {}", log.display()), error.to_string())
        })?;

        let child = command
            .stdin(Stdio::null())
            .stdout(output)
            .stderr(errors)
            .process_group(0)
            .spawn()
            .map_err(|error| Stop::failed(format!("cannot start {program}"), error.to_string()))?;

        Ok(Self {
            child,
            ended: false,
        })
    }

    pub fn poll(&mut self, signals: &Signals) -> Result<Option<ExitStatus>, Stop> {
        if let Some(interrupt) = signals.received() {
            self.stop(interrupt.for_children());
            return Err(Stop::Interrupted(interrupt));
        }
        std::thread::sleep(POLL);

        let status = self
            .child
            .try_wait()
            .map_err(|error| Stop::failed("cannot wait for a child process", error.to_string()))?;
        self.ended = status.is_some();

        Ok(status)
    }

    pub fn wait(&mut self, signals: &Signals) -> Result<ExitStatus, Stop> {
        loop {
            if let Some(status) = self.poll(signals)? {
                return Ok(status);
            }
        }
    }

    /// The exit status when the child ends within `limit`. A child that
    /// runs longer is killed with its process group, and it has no status.
    /// `waiting` runs after each poll that finds the child running.
    pub fn wait_within(
        &mut self,
        signals: &Signals,
        limit: Duration,
        mut waiting: impl FnMut(),
    ) -> Result<Option<ExitStatus>, Stop> {
        let started = Instant::now();

        loop {
            if let Some(status) = self.poll(signals)? {
                return Ok(Some(status));
            }
            if started.elapsed() >= limit {
                self.stop(Signal::KILL);
                return Ok(None);
            }

            waiting();
        }
    }

    fn stop(&mut self, signal: Signal) {
        let _ = kill_process_group(Pid::from_child(&self.child), signal);
        let _ = self.child.wait();
        self.ended = true;
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if !self.ended {
            self.stop(Signal::KILL);
        }
    }
}

pub struct Completed {
    pub status: ExitStatus,
    pub output: String,
}

pub fn run(command: Command, log: &Path, signals: &Signals) -> Result<Completed, Stop> {
    let status = Running::start(command, log)?.wait(signals)?;

    Ok(Completed {
        status,
        output: read(log)?,
    })
}

pub fn output(mut command: Command, signals: &Signals) -> Result<std::io::Result<Output>, Stop> {
    let output = command.output();
    signals.check()?;

    Ok(output)
}

pub fn read(log: &Path) -> Result<String, Stop> {
    std::fs::read_to_string(log)
        .map_err(|error| Stop::failed(format!("cannot read {}", log.display()), error.to_string()))
}
