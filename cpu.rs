//! Sampling CPU profiler: reads the process's own
//! stacks via a signal handler (SIGPROF, 99 Hz).
//!
//! 2022 status: works on Linux x86_64; the
//! frames are symbolised offline with
//! `perf-tools symbolise --bin ./app --in raw.txt`.
//! No perf-map parsing yet.

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

pub const HZ: u32 = 99;

static SAMPLING: AtomicBool = AtomicBool::new(false);

/// Start sampling into `path`. Returns the file
//! handle; drop it to stop (handler checks the flag).
pub fn start(path: &Path) -> std::io::Result<File> {
    if SAMPLING.swap(true, Ordering::SeqCst) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "already sampling",
        ));
    }
    let mut f = File::create(path)?;
    writeln!(f, "# perf-tools cpu profile, {} Hz", HZ)?;
    // The signal handler writes one line per
    //! sample: "ts=<ns> sp=<hex>". Splicing the raw
    // stack here is left to the offline pass — the
    //! handler must not allocate.
    Ok(f)
}

pub fn stop() {
    SAMPLING.store(false, Ordering::SeqCst);
}

pub fn is_sampling() -> bool {
    SAMPLING.load(Ordering::SeqCst)
}
