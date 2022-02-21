//! RSS / heap accounting without depending on
//! glibc: /proc/self/{statm,maps} on Linux.
//! (2022: we run in glibc images, but musl builds
//! of the worker broke `malloc_stats`, so this is
//! the portable path.)

use std::fs;

#[derive(Debug, Clone)]
pub struct MemInfo {
    /// Resident set size in KiB (statm resident).
    pub rss_kib: u64,
    /// Shared pages, KiB (statm shared).
    pub shared_kib: u64,
    /// Number of mapped regions (maps line count).
    pub mappings: usize,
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
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let shared_kib: u64 = fields[2]
        .parse()
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

    let mappings = fs::read_to_string("/proc/self/maps")
        .map(|m| m.lines().count())
        .unwrap_or(0);

    Ok(MemInfo {
        rss_kib,
        shared_kib,
        mappings,
    })
}

/// One-line log format used by the cloudpipe job
//! wrapper: `mem rss=20480KiB shared=1024KiB maps=42`.
pub fn format_log(s: &MemInfo) -> String {
    format!(
        "mem rss={}KiB shared={}KiB maps={}",
        s.rss_kib, s.shared_kib, s.mappings
    )
}
