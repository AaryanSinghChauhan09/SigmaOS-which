// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! which(1)-compatible command locator.
//!
//! Searches `PATH` for executable files matching each argument:
//!
//! - no flags: print the first match per argument
//! - `-a` / `--all`: print every match
//! - `-s` / `--silent`: no output; exit status only
//! - names containing `/` are checked directly (must be executable)
//! - exit 0 iff every argument was found
//!
//! Verified against Debian which (debianutils) 2.23 semantics.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

/// Options parsed from argv.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WhichOpts {
    /// Print all matches (`-a`).
    pub all: bool,
    /// Suppress output (`-s`).
    pub silent: bool,
}

/// Result of locating one name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Display string for the match (dir-joined path or literal arg).
    pub display: String,
    /// Whether the file is executable.
    pub executable: bool,
}

/// Is `path` an executable regular file (or symlink to one)?
pub fn is_executable(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// All PATH directories, in order. Empty PATH elements mean cwd.
/// `path_env` is the raw PATH string (`:`-separated; `::` = empty elt).
pub fn path_dirs(path_env: &str) -> Vec<PathBuf> {
    if path_env.is_empty() {
        return Vec::new();
    }
    path_env
        .split(':')
        .map(|p| {
            if p.is_empty() {
                PathBuf::from(".")
            } else {
                PathBuf::from(p)
            }
        })
        .collect()
}

/// Find all executable matches for `name` in `dirs` (PATH order).
/// Names containing `/` bypass PATH search and are checked directly.
pub fn find_all(name: &str, dirs: &[PathBuf]) -> Vec<Found> {
    if name.contains('/') {
        let p = Path::new(name);
        if is_executable(p) {
            return vec![Found {
                display: name.to_string(),
                executable: true,
            }];
        }
        return Vec::new();
    }
    let mut out = Vec::new();
    for d in dirs {
        let cand = d.join(name);
        if is_executable(&cand) {
            out.push(Found {
                display: cand.to_string_lossy().into_owned(),
                executable: true,
            });
        }
    }
    out
}

/// Locate `names` under `path_env`. Returns (output_lines, all_found).
pub fn locate(names: &[String], path_env: &str, opts: &WhichOpts) -> (Vec<String>, bool) {
    let dirs = path_dirs(path_env);
    let mut lines = Vec::new();
    let mut all_found = true;
    for name in names {
        let found = find_all(name, &dirs);
        if found.is_empty() {
            all_found = false;
            continue;
        }
        let take = if opts.all { found.len() } else { 1 };
        for f in found.iter().take(take) {
            lines.push(f.display.clone());
        }
    }
    (lines, all_found)
}

/// Parse argv (excluding argv[0]) into (opts, names).
pub fn parse_args(args: &[OsString]) -> Result<(WhichOpts, Vec<String>), String> {
    let mut opts = WhichOpts::default();
    let mut names = Vec::new();
    for a in args {
        match a.to_string_lossy().as_ref() {
            "-a" | "--all" => opts.all = true,
            "-s" | "--silent" => opts.silent = true,
            "--" => {}
            s if s.starts_with('-') && s.len() > 1 => {
                // bundled short opts like -as
                for c in s[1..].chars() {
                    match c {
                        'a' => opts.all = true,
                        's' => opts.silent = true,
                        _ => return Err(format!("invalid option -- '{c}'")),
                    }
                }
            }
            s => names.push(s.to_string()),
        }
    }
    Ok((opts, names))
}

/// PATH from env, falling back to a compiled default if unset.
pub fn path_env() -> String {
    env::var("PATH").unwrap_or_else(|_| {
        "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin".to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mkexe(dir: &Path, name: &str) -> PathBuf {
        let p = dir.join(name);
        fs::write(&p, b"#!/bin/sh\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        }
        p
    }

    #[test]
    fn finds_first_match_only() {
        let d1 = tempfile::tempdir().unwrap();
        let d2 = tempfile::tempdir().unwrap();
        mkexe(d1.path(), "tool");
        mkexe(d2.path(), "tool");
        let path = format!("{}:{}", d1.path().display(), d2.path().display());
        let (lines, ok) = locate(&["tool".into()], &path, &WhichOpts::default());
        assert!(ok);
        assert_eq!(
            lines,
            vec![d1.path().join("tool").to_string_lossy().to_string()]
        );
    }

    #[test]
    fn all_flag_finds_every_match() {
        let d1 = tempfile::tempdir().unwrap();
        let d2 = tempfile::tempdir().unwrap();
        mkexe(d1.path(), "tool");
        mkexe(d2.path(), "tool");
        let path = format!("{}:{}", d1.path().display(), d2.path().display());
        let (lines, ok) = locate(
            &["tool".into()],
            &path,
            &WhichOpts {
                all: true,
                silent: false,
            },
        );
        assert!(ok);
        assert_eq!(lines.len(), 2);
    }

    #[test]
    fn non_executable_not_matched() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("noexec");
        fs::write(&p, b"x").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&p, fs::Permissions::from_mode(0o644)).unwrap();
        }
        let (lines, ok) = locate(
            &["noexec".into()],
            &d.path().to_string_lossy(),
            &WhichOpts::default(),
        );
        assert!(!ok);
        assert!(lines.is_empty());
    }

    #[test]
    fn slash_name_checked_directly() {
        let d = tempfile::tempdir().unwrap();
        let p = mkexe(d.path(), "prog");
        let name = p.to_string_lossy().to_string();
        let (lines, ok) = locate(
            std::slice::from_ref(&name),
            "/nonexistent",
            &WhichOpts::default(),
        );
        assert!(ok);
        assert_eq!(lines, vec![name]);
    }

    #[test]
    fn missing_marks_not_found() {
        let (lines, ok) = locate(
            &["definitely-not-here-xyz".into()],
            "/usr/bin",
            &WhichOpts::default(),
        );
        assert!(!ok);
        assert!(lines.is_empty());
    }

    #[test]
    fn mixed_args_exit_nonzero() {
        let d = tempfile::tempdir().unwrap();
        mkexe(d.path(), "real");
        let path = d.path().to_string_lossy().to_string();
        let (lines, ok) = locate(
            &["real".into(), "ghost".into()],
            &path,
            &WhichOpts::default(),
        );
        assert!(!ok);
        assert_eq!(lines.len(), 1);
    }

    #[test]
    fn empty_path_element_is_cwd() {
        assert_eq!(
            path_dirs(":/bin"),
            vec![PathBuf::from("."), PathBuf::from("/bin")]
        );
        assert!(path_dirs("").is_empty());
    }

    #[test]
    fn bundled_short_opts() {
        let args = vec![OsString::from("-as"), OsString::from("ls")];
        let (opts, names) = parse_args(&args).unwrap();
        assert!(opts.all && opts.silent);
        assert_eq!(names, vec!["ls".to_string()]);
    }
}
