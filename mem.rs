//! RSS / heap accounting (2024-08: smaps_rollup
//! added).
//!
//! /proc/self/statm is fast but only gives RSS +
//! shared. For the "did the heap actually grow
//! during this stage" question we need the
//! breakdown; /proc/self/smaps_rollup is one
//! read, ~20 lines, no allocation storm (unlike
//! full /proc/self/smaps on a big process).
use std::fs;

#[derive(Debug, Clone)]
pub struct MemInfo {
    /// Resident set size in KiB (statm resident).
    pub rss_kib: u64,
    /// Shared pages, KiB (statm shared).
    pub shared_kib: u64,
    /// Number of mapped regions (maps line count).
    pub mappings: usize,
    /// Heap from smaps_rollup, KiB (0 if unavailable).
    pub heap_kib: u64,
}

impl MemInfo {
    pub fn rss_bytes(&self) -> u64 {
        self.rss_kib * 1024
    }
}

pub fn snapshot() -> std::io::Result<MemInfo> {
    let statm = fs::read_to_string("/proc/self/statm")?;
    let fields: Vec<&str> = statm.split_whitespace().collect();
    if fields.len() < 3 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "short statm",
        ));
    }
    let rss_kib: u64 = fields[1]
        .parse()
        .map_err(|e| std::io::Error::new(
            std::io::ErrorKind::InvalidData, e))?;
    let shared_kib: u64 = fields[2]
        .parse()
        .map_err(|e| std::io::Error::new(
            std::io::ErrorKind::InvalidData, e))?;
    let mappings = fs::read_to_string("/proc/self/maps")
        .map(|m| m.lines().count())
        .unwrap_or(0);
    let heap_kib = read_smaps_rollup_heap();
    Ok(MemInfo {
        rss_kib,
        shared_kib,
        mappings,
        heap_kib,
    })
}

fn read_smaps_rollup_heap() -> u64 {
    // "Heap:  <kB> kB" is one of the fixed lines;
    // the file is ~20 lines, safe to read whole.
    let Ok(src) =
        fs::read_to_string("/proc/self/smaps_rollup")
    else {
        return 0;
    };
    for line in src.lines() {
        if let Some(rest) = line.strip_prefix("Heap:") {
            let kb = rest
                .trim_start()
                .split_whitespace()
                .next()
                .and_then(|s| s.parse().ok());
            if let Some(v) = kb {
                return v;
            }
        }
    }
    0
}

/// One-line log format used by the cloudpipe job
//! wrapper: `mem rss=20480KiB shared=1024KiB
//! maps=42 heap=4096KiB`.
pub fn format_log(s: &MemInfo) -> String {
    format!(
        "mem rss={}KiB shared={}KiB maps={} heap={}KiB",
        s.rss_kib, s.shared_kib, s.mappings, s.heap_kib
    )
}
