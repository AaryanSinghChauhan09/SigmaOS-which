# SigmaOS-which

which(1)-compatible PATH search: first/all matches, -s silent, slash-path direct check, executability test

**Status:** Stable · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `which`, `sigmaos-which`
- **Depends on:** none declared
- **Test evidence:** `cargo test: 8 unit tests green; verified vs debianutils which 2.23; clippy -D warnings clean; fmt clean`
- **Next milestone:** --read-alias/--skip-alias (bash integration); tilde expansion; non-PATH env

## Overview

> `which(1)`-compatible PATH search (debianutils semantics)

Locates executables on `PATH` — a faithful reimplementation of the
`which` shipped by Debian's `debianutils`, verified against
`which 2.23`.

## Details

- **Kind:** binary + library (`sigmaos-which`)
- **Language:** Rust
- **Maturity:** stable — 8 unit tests green; `clippy -D warnings` clean;
  `fmt` clean
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
which [-as] name...
```

- `-a` — print **all** matches, not just the first
- `-s` — silent: exit status only, no output
- names containing `/` are checked directly (executability required)
- exit 0 iff **every** argument is found
- empty PATH elements mean cwd; `::` handled

## Library

`WhichOpts`, `locate`, `find_all`, `path_dirs`, `is_executable`,
`parse_args`, `path_env`.

## What's next

`--read-alias`/`--skip-alias` (bash integration); tilde expansion;
non-PATH env — see `COMPONENT.toml`.

## See Also

- SigmaOS-type / SigmaOS-command-not-found (shell builtins)
- SigmaOS-tempfile — sibling core tool

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-which)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
