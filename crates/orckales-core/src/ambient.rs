use std::cell::RefCell;
use std::collections::BTreeSet;

#[derive(Default)]
struct Window {
    work: u64,
    entered: BTreeSet<String>,
}

thread_local! {
    static WINDOW: RefCell<Option<Window>> = const { RefCell::new(None) };
}

/// Deterministic work counts for the work bound: a count, never a time.
///
/// A count reaches the history that runs on the same thread. It does nothing
/// when no history runs, and nothing on a thread that the driver did not
/// start the history on.
pub mod work {
    /// Counts one unit of work in the history that runs on this thread.
    pub fn tick() {
        add(1);
    }

    /// Counts `units` units of work in the history that runs on this thread.
    pub fn add(units: u64) {
        super::WINDOW.with(|window| {
            if let Some(window) = window.borrow_mut().as_mut() {
                window.work += units;
            }
        });
    }
}

/// Reports where production decides whether it enters the declared state
/// `state`. The running history enters the state when `entered` is true.
///
/// A report reaches the history that runs on the same thread. It does
/// nothing when no history runs, and nothing on another thread.
pub fn probe(state: &str, entered: bool) {
    if !entered {
        return;
    }

    WINDOW.with(|window| {
        if let Some(window) = window.borrow_mut().as_mut() {
            window.entered.insert(state.to_string());
        }
    });
}

#[cfg(feature = "oracle")]
pub(crate) fn open() {
    WINDOW.with(|window| *window.borrow_mut() = Some(Window::default()));
}

#[cfg(feature = "oracle")]
pub(crate) fn close() -> (u64, BTreeSet<String>) {
    let window = WINDOW
        .with(|window| window.borrow_mut().take())
        .unwrap_or_default();

    (window.work, window.entered)
}
