// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! which — locate commands in PATH.

use std::env;
use std::ffi::OsString;
use std::process::ExitCode;

use sigmaos_which::{locate, parse_args, path_env};

const USAGE: &str = "Usage: which [-as] args\n";

fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let (opts, names) = match parse_args(&args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            eprintln!("{USAGE}");
            return ExitCode::from(1);
        }
    };
    let path = path_env();
    let (lines, all_found) = locate(&names, &path, &opts);
    if !opts.silent {
        for l in &lines {
            println!("{l}");
        }
    }
    if all_found {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
