//! Child processes that stop when the gap check gets a signal.

use std::fs::File;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rustix::process::{Pid, Signal, kill_process_group};
use signal_hook::consts::{SIGINT, SIGTERM};

use super::protocol::Stop;

const POLL: Duration = Duration::from_millis(100);

/// The signals that stop a run.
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

    fn received(&self) -> Option<i32> {
        if self.interrupt.load(Ordering::SeqCst) {
            return Some(SIGINT);
        }
        if self.terminate.load(Ordering::SeqCst) {
            return Some(SIGTERM);
        }

        None
    }
}

/// A child in its own process group, with its output in the file `log`.
pub struct Running {
    child: Child,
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

        Ok(Self { child })
    }

    /// The exit status when the child has ended. A signal ends the child's
    /// process group and stops the run.
    pub fn poll(&mut self, signals: &Signals) -> Result<Option<ExitStatus>, Stop> {
        if let Some(signal) = signals.received() {
            self.stop(signal);
            return Err(Stop::Signalled(signal));
        }
        std::thread::sleep(POLL);

        self.child
            .try_wait()
            .map_err(|error| Stop::failed("cannot wait for a child process", error.to_string()))
    }

    pub fn wait(&mut self, signals: &Signals) -> Result<ExitStatus, Stop> {
        loop {
            if let Some(status) = self.poll(signals)? {
                return Ok(status);
            }
        }
    }

    fn stop(&mut self, signal: i32) {
        let signal = if signal == SIGINT {
            Signal::INT
        } else {
            Signal::TERM
        };
        let _ = kill_process_group(Pid::from_child(&self.child), signal);
        let _ = self.child.wait();
    }
}

/// Runs `command` to its end and returns its status and its output.
pub fn run(command: Command, log: &Path, signals: &Signals) -> Result<(ExitStatus, String), Stop> {
    let status = Running::start(command, log)?.wait(signals)?;
    let output = std::fs::read_to_string(log).map_err(|error| {
        Stop::failed(format!("cannot read {}", log.display()), error.to_string())
    })?;

    Ok((status, output))
}
