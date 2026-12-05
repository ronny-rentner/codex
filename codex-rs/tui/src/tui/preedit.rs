use std::io;
use std::io::Write;
use std::sync::atomic::AtomicU8;
use std::sync::atomic::Ordering;

// DECRPM states: 0 unsupported, 1 enabled, 2 disabled.
static FORWARDING: AtomicU8 = AtomicU8::new(0);

#[cfg(unix)]
pub(super) fn initialize(report: Option<u8>) -> io::Result<()> {
    FORWARDING.store(report.unwrap_or(0), Ordering::Relaxed);
    set_enabled(false)
}

pub(crate) fn set_enabled(enabled: bool) -> io::Result<()> {
    let state = FORWARDING.load(Ordering::Relaxed);
    let wanted = if enabled { 1 } else { 2 };
    if state == 0 || state == wanted {
        return Ok(());
    }
    let mut output = io::stdout().lock();
    output.write_all(if enabled {
        b"\x1b[?2035h"
    } else {
        b"\x1b[?2035l"
    })?;
    output.flush()?;
    FORWARDING.store(wanted, Ordering::Relaxed);
    Ok(())
}
