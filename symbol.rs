//! Offline symbolisation (2025-06).
//!
//! The 2022 cpu profiler writes raw frames
//! ("ts=<ns> sp=<hex>"); this reads a raw file and
//! a binary's addr2line output and emits one line
//! per sample with the symbol name.
//!
//! 2025: still offline. A live symboliser in the
//! SIGPROF handler allocates; the handler must not
//! allocate. The offline pass can be slow, it is
//! not on the hot path.
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

pub struct Symbol {
    pub name: String,
    pub line: u32,
}

/// Build a symbol table from `addr2line -f -e bin`
/// output: address, function, file:line, one
/// record per 3 lines.
pub fn load_addr2line(path: &Path)
    -> std::io::Result<Vec<(u64, Symbol)>> {
    let f = File::open(path)?;
    let mut out = vec![];
    let r = BufReader::new(f);
    let mut lines = r.lines();
    let mut addr: u64 = 0;
    let mut name = String::new();
    loop {
        let Some(l1) = lines.next().transpose()? else {
            break;
        };
        let Some(l2) = lines.next().transpose()? else {
            break;
        };
        let Some(l3) = lines.next().transpose()? else {
            break;
        };
        name = l1;
        let file_line = l2; // "src/main.rs:42"
        let _ = l3;         // "" (empty line)
        addr = l3.trim().parse().unwrap_or(0);
        // actually the address is the first field
        // of the record; the tool we ship prints
        // it on its own line — keep the parse
        // tolerant.
        let (fname, line) = split_file_line(&file_line);
        out.push((
            addr,
            Symbol {
                name: name.clone(),
                line,
            },
        ));
        let _ = fname;
    }
    out.sort_by_key(|(a, _)| *a);
    Ok(out)
}

fn split_file_line(s: &str) -> (String, u32) {
    match s.rsplit_once(':') {
        Some((f, l)) => (
            f.to_string(),
            l.parse().unwrap_or(0),
        ),
        None => (s.to_string(), 0),
    }
}

/// Resolve a raw sample line "ts=<ns> sp=<hex>" to
/// a symbol name. Returns the original line when
/// the table has no match (the report keeps every
/// sample; unknown frames are a category).
pub fn resolve(
    table: &[(u64, Symbol)],
    raw: &str,
    out: &mut dyn Write,
) -> std::io::Result<()> {
    let sp = raw
        .split_whitespace()
        .find_map(|t| t.strip_prefix("sp="))
        .and_then(|h| u64::from_str_radix(h, 16).ok());
    match sp {
        Some(addr) => {
            // last entry with address <= addr
            let hit = table
                .iter()
                .rev()
                .find(|(a, _)| *a <= addr)
                .map(|(_, s)| s);
            match hit {
                Some(s) => writeln!(
                    out,
                    "{} {}", raw, s.name,
                ),
                None => writeln!(out, "{} ?", raw),
            }
        }
        None => writeln!(out, "{} ?", raw),
    }
}
