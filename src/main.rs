// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! which — locate commands in PATH (Debian debianutils port).

use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    let argv: Vec<OsString> = std::env::args_os().collect();
    let argv0 = argv.first().cloned().unwrap_or_default();
    let args: Vec<OsString> = argv.iter().skip(1).cloned().collect();
    ExitCode::from((sigmaos_which::run(&argv0, &args) & 0xff) as u8)
}
