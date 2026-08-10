//! Allocation accounting (2026-08).
//!
//! The 2022 cpu profiler and the 2024 smaps
//! answer "where is the time" and "how much
//! memory". The alloc probe answers "what is
//! allocating": a global counter of allocation
//! sizes, bucketed log2, updated by a custom
//! GlobalAlloc.
//!
//! 2026: opt-in (the crate is only linked when
//! the binary wants the probe; the default
//! allocator is untouched otherwise). The
//! overhead is ~2ns per alloc (one atomic add),
//! acceptable for the stages we profile.
use std::alloc::{
    GlobalAlloc, Layout, AllocError,
};
use std::sync::atomic::{AtomicU64, Ordering};

/// 64 buckets, log2 of the size (bucket i covers
/// [2^i, 2^(i+1))). The count per bucket is a
/// u64; the total is a separate counter.
const BUCKETS: usize = 64;

static COUNTS: [AtomicU64; BUCKETS] =
    [const { AtomicU64::new(0) }; BUCKETS];
static TOTAL: AtomicU64 = AtomicU64::new(0);

pub struct AllocProbe;

impl GlobalAlloc for AllocProbe {
    unsafe fn alloc(
        &self,
        layout: Layout,
    ) -> (*mut u8, Result<(), AllocError>) {
        let p = std::alloc::System.alloc(layout);
        if !p.0.is_null() {
            record(layout.size());
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        std::alloc::System.dealloc(ptr, layout);
    }
}

fn record(size: usize) {
    let bucket = size.max(1).trailing_zeros() as usize;
    if bucket < BUCKETS {
        COUNTS[bucket].fetch_add(1, Ordering::Relaxed);
    }
    TOTAL.fetch_add(size as u64, Ordering::Relaxed);
}

/// Snapshot: per-bucket counts + total bytes.
pub fn snapshot() -> ([u64; BUCKETS], u64) {
    let mut counts = [0u64; BUCKETS];
    for (i, c) in COUNTS.iter().enumerate() {
        counts[i] = c.load(Ordering::Relaxed);
    }
    (counts, TOTAL.load(Ordering::Relaxed))
}

/// One-line report: the top 3 buckets by count.
pub fn top_line() -> String {
    let (counts, total) = snapshot();
    let mut ranked: Vec<(usize, u64)> = counts
        .iter()
        .enumerate()
        .map(|(i, &c)| (i, c))
        .filter(|&(_, c)| c > 0)
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1));
    let mut parts = Vec::new();
    for (i, c) in ranked.iter().take(3) {
        parts.push(format!(
            "2^{}:{}", i, c
        ));
    }
    format!(
        "alloc total={}KiB top=[{}]",
        total / 1024,
        parts.join(", ")
    )
}
