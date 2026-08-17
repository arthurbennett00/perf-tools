# Changelog

## 0.2.0 - 2026-08-17
* alloc probe: GlobalAlloc, 64 log2 buckets,
  ~2ns/alloc overhead, opt-in link
* snapshot() + top_line() for the job log

## 0.1.1 - 2025-06-09
* offline symboliser (addr2line, no allocation
  in the SIGPROF handler)

## 0.1.0 - 2024-08-12
* smaps_rollup heap in the mem snapshot
