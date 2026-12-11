// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! which(1)-compatible command locator — faithful port of the Debian
//! debianutils `which` POSIX-shell implementation.
//!
//! Semantics mirrored from the reference script:
//!
//! - `getopts as`: `-a` print all matches, `-s` silent; options may be
//!   clustered (`-as`); parsing stops at the first non-option operand or
//!   a `--` terminator; anything after that is an operand.
//! - Illegal option: the shell's getopts writes `Illegal option -X` to
//!   stderr; the script then prints `Usage: $0 [-as] args` to *stdout*
//!   (suppressed when `-s` was already seen) and exits 2.
//! - No operands: exit 1, no output.
//! - Unset PATH falls back to the shell's default PATH; a set-but-empty
//!   PATH searches nothing.
//! - A PATH ending in `<non-colon>:` gets an extra `:` appended so the
//!   trailing empty element (cwd) survives field splitting.
//! - Field splitting is on `:` only; a single trailing empty field is
//!   dropped; empty elements mean `.` and display as `./name`.
//! - Names containing `/` are tested literally; others are searched in
//!   PATH order. A match requires `-f` (regular file, symlinks followed)
//!   and `-x` (access(X_OK) semantics). Display is the literal
//!   `element/name` concatenation — no normalization.
//! - `-a` prints every match; without it only the first per name.
//!   Exit 0 iff every operand was found.
//!
//! Verified against Debian which (debianutils) via differential testing.

use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::OnceLock;

/// Shell default PATH used when PATH is unset (dash's compiled default).
const DEFAULT_PATH: &[u8] = b"/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WhichOpts {
    /// Print all matches (`-a`).
    pub all: bool,
    /// Suppress output (`-s`).
    pub silent: bool,
}

/// Result of option parsing.
pub enum ParseResult {
    /// Options parsed; operands follow.
    Ok(WhichOpts, Vec<OsString>),
    /// getopts hit an illegal option character; bool = SILENT already set.
    Illegal(u8, bool),
}

/// POSIX `getopts as` over `args` (argv without argv[0]).
///
/// Mirrors dash getopts: `-` alone and the first non-option argument
/// terminate option processing; `--` terminates it and is consumed;
/// `--x` (any arg starting with `--` other than exactly `--`) is an
/// illegal `-` option; clusters are scanned left to right and the first
/// unknown character aborts with that character as optopt.
pub fn parse_args(args: &[OsString]) -> ParseResult {
    let mut opts = WhichOpts::default();
    let mut i = 0usize;
    while i < args.len() {
        let a = args[i].as_bytes();
        if a == b"--" {
            i += 1;
            return ParseResult::Ok(opts, args[i..].to_vec());
        }
        if a == b"-" || !a.starts_with(b"-") {
            return ParseResult::Ok(opts, args[i..].to_vec());
        }
        if a.starts_with(b"--") {
            return ParseResult::Illegal(b'-', opts.silent);
        }
        for &c in &a[1..] {
            match c {
                b'a' => opts.all = true,
                b's' => opts.silent = true,
                _ => return ParseResult::Illegal(c, opts.silent),
            }
        }
        i += 1;
    }
    ParseResult::Ok(opts, Vec::new())
}

/// Process credentials for access(X_OK) checks, parsed once from
/// /proc/self/status (real uid/gid + supplementary groups).
struct Creds {
    uid: u32,
    gid: u32,
    groups: Vec<u32>,
}

fn creds() -> &'static Creds {
    static CREDS: OnceLock<Creds> = OnceLock::new();
    CREDS.get_or_init(|| {
        let mut uid = u32::MAX;
        let mut gid = u32::MAX;
        let mut groups = Vec::new();
        if let Ok(status) = fs::read_to_string("/proc/self/status") {
            for line in status.lines() {
                if let Some(rest) = line.strip_prefix("Uid:") {
                    uid = rest
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(u32::MAX);
                } else if let Some(rest) = line.strip_prefix("Gid:") {
                    gid = rest
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(u32::MAX);
                } else if let Some(rest) = line.strip_prefix("Groups:") {
                    groups = rest
                        .split_whitespace()
                        .filter_map(|v| v.parse().ok())
                        .collect();
                }
            }
        }
        Creds { uid, gid, groups }
    })
}

/// access(path, X_OK) approximation for regular files: owner/group/other
/// execute bits against real uid/gid/groups (ACLs not modeled).
fn x_ok(md: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    let mode = md.mode();
    let c = creds();
    if c.uid == 0 {
        return mode & 0o111 != 0;
    }
    if c.uid == md.uid() {
        return mode & 0o100 != 0;
    }
    if c.gid == md.gid() || c.groups.contains(&md.gid()) {
        return mode & 0o010 != 0;
    }
    mode & 0o001 != 0
}

/// `[ -f path ] && [ -x path ]` — stat (symlinks followed) regular file
/// plus execute permission.
pub fn is_file_exec(path: &Path) -> bool {
    match fs::metadata(path) {
        Ok(md) => md.is_file() && x_ok(&md),
        Err(_) => false,
    }
}

/// PATH as raw bytes: unset → shell default; set (even empty) → verbatim.
pub fn path_env() -> Vec<u8> {
    match env::var_os("PATH") {
        Some(p) => p.as_bytes().to_vec(),
        None => DEFAULT_PATH.to_vec(),
    }
}

/// Apply the script's `case $PATH in (*[!:]:)` quirk and split into
/// fields on `:`. A trailing `:` after a non-colon gets another `:`
/// appended; field splitting then drops exactly one trailing empty
/// field. Empty PATH yields zero elements.
pub fn path_elements(path: &[u8]) -> Vec<Vec<u8>> {
    let mut p = path.to_vec();
    let n = p.len();
    if n >= 2 && p[n - 1] == b':' && p[n - 2] != b':' {
        p.push(b':');
    }
    if p.is_empty() {
        return Vec::new();
    }
    let mut v: Vec<Vec<u8>> = p.split(|&b| b == b':').map(|s| s.to_vec()).collect();
    if p.last() == Some(&b':') {
        v.pop();
    }
    v
}

/// Display path for an element: empty element becomes `.`; the result
/// is the literal `element + "/" + name` concatenation.
fn display_path(element: &[u8], name: &[u8]) -> Vec<u8> {
    let el = if element.is_empty() {
        b".".as_slice()
    } else {
        element
    };
    let mut out = Vec::with_capacity(el.len() + 1 + name.len());
    out.extend_from_slice(el);
    out.push(b'/');
    out.extend_from_slice(name);
    out
}

/// Write one output line; BrokenPipe exits 141 like SIGPIPE death.
fn puts_line(out: &mut impl Write, bytes: &[u8], silent: bool) -> io::Result<()> {
    if silent {
        return Ok(());
    }
    out.write_all(bytes)?;
    out.write_all(b"\n")?;
    Ok(())
}

/// Run the full which(1) algorithm. `argv0` is used verbatim in the
/// usage diagnostic. Returns the process exit code.
pub fn run(argv0: &OsStr, args: &[OsString]) -> i32 {
    let mut stdout = io::stdout().lock();
    let mut stderr = io::stderr().lock();

    let (opts, operands) = match parse_args(args) {
        ParseResult::Ok(o, ops) => (o, ops),
        ParseResult::Illegal(c, silent) => {
            // getopts diagnostic on stderr is unconditional.
            let _ = stderr.write_all(b"Illegal option -");
            let _ = stderr.write_all(&[c]);
            let _ = stderr.write_all(b"\n");
            let _ = stderr.flush();
            // The script's puts() honors SILENT already accumulated.
            if !silent {
                let mut line = b"Usage: ".to_vec();
                line.extend_from_slice(argv0.as_bytes());
                line.extend_from_slice(b" [-as] args\n");
                if stdout
                    .write_all(&line)
                    .and_then(|_| stdout.flush())
                    .is_err()
                {
                    return write_fail_rc(&io::Error::last_os_error());
                }
            }
            return 2;
        }
    };

    if operands.is_empty() {
        return 1;
    }

    let path = path_env();
    let elements = path_elements(&path);

    let mut all_ret = 0i32;
    for prog in &operands {
        let name_bytes = prog.as_bytes();
        let mut ret = 1i32;
        if name_bytes.contains(&b'/') {
            if is_file_exec(Path::new(prog)) {
                if let Err(e) = puts_line(&mut stdout, name_bytes, opts.silent) {
                    return write_fail_rc(&e);
                }
                ret = 0;
            }
        } else {
            for el in &elements {
                let cand = display_path(el, name_bytes);
                if is_file_exec(Path::new(OsStr::from_bytes(&cand))) {
                    if let Err(e) = puts_line(&mut stdout, &cand, opts.silent) {
                        return write_fail_rc(&e);
                    }
                    ret = 0;
                    if !opts.all {
                        break;
                    }
                }
            }
        }
        if ret != 0 {
            all_ret = 1;
        }
    }
    let _ = stdout.flush();
    all_ret
}

/// Exit status for a failed stdout/stderr write: EPIPE dies like
/// SIGPIPE (141); anything else follows `set -e` (1).
fn write_fail_rc(e: &io::Error) -> i32 {
    if e.kind() == io::ErrorKind::BrokenPipe {
        141
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn oss(args: &[&str]) -> Vec<OsString> {
        args.iter().map(OsString::from).collect()
    }

    #[test]
    fn parse_short_opts_and_operands() {
        // Arrange & Act
        let r = parse_args(&oss(&["-a", "-s", "ls"]));
        // Assert
        match r {
            ParseResult::Ok(o, ops) => {
                assert!(o.all && o.silent);
                assert_eq!(ops, oss(&["ls"]));
            }
            _ => panic!("expected Ok"),
        }
    }

    #[test]
    fn parse_stops_at_first_operand() {
        // Arrange & Act: `-a` after `ls` is an operand, not an option
        let r = parse_args(&oss(&["ls", "-a"]));
        // Assert
        match r {
            ParseResult::Ok(_, ops) => assert_eq!(ops, oss(&["ls", "-a"])),
            _ => panic!("expected Ok"),
        }
    }

    #[test]
    fn parse_double_dash_terminates() {
        // Arrange & Act
        let r = parse_args(&oss(&["--", "-a", "x"]));
        // Assert
        match r {
            ParseResult::Ok(_, ops) => assert_eq!(ops, oss(&["-a", "x"])),
            _ => panic!("expected Ok"),
        }
    }

    #[test]
    fn parse_illegal_option_reports_char_and_silent() {
        // Arrange & Act: `-sz` applies s then fails on z
        let r = parse_args(&oss(&["-sz"]));
        // Assert
        match r {
            ParseResult::Illegal(c, silent) => {
                assert_eq!(c, b'z');
                assert!(silent);
            }
            _ => panic!("expected Illegal"),
        }
    }

    #[test]
    fn parse_double_dash_word_is_illegal_dash() {
        // Arrange & Act
        let r = parse_args(&oss(&["--all"]));
        // Assert
        match r {
            ParseResult::Illegal(c, silent) => {
                assert_eq!(c, b'-');
                assert!(!silent);
            }
            _ => panic!("expected Illegal"),
        }
    }

    #[test]
    fn path_elements_trailing_colon_quirk() {
        // Arrange & Act & Assert: "/a:" gains a cwd element
        assert_eq!(path_elements(b"/a:"), vec![b"/a".to_vec(), Vec::new()]);
        let v = path_elements(b"/a:b");
        assert_eq!(v, vec![b"/a".to_vec(), b"b".to_vec()]);
        // "/a::" keeps one empty element
        let v = path_elements(b"/a::");
        assert_eq!(v, vec![b"/a".to_vec(), Vec::new()]);
        // "/a:::" keeps two
        let v = path_elements(b"/a:::");
        assert_eq!(v, vec![b"/a".to_vec(), Vec::new(), Vec::new()]);
        // empty PATH -> no elements
        assert!(path_elements(b"").is_empty());
        // ":" -> one empty element
        assert_eq!(path_elements(b":"), vec![Vec::new()]);
    }

    #[test]
    fn display_path_uses_literal_concat() {
        // Arrange & Act & Assert
        assert_eq!(display_path(b"", b"ls"), b"./ls".to_vec());
        assert_eq!(display_path(b"/a/", b"ls"), b"/a//ls".to_vec());
        assert_eq!(display_path(b".", b"ls"), b"./ls".to_vec());
        assert_eq!(display_path(b"/a/.", b"ls"), b"/a/./ls".to_vec());
    }
}
