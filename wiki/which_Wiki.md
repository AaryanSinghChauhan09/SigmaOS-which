# SigmaOS-which Component Wiki

which(1)-compatible PATH search: first/all matches, -s silent, slash-path direct check, executability test

## Overview

SigmaOS-which is a SigmaOS component. **Kind:** library · **Category:** system

**Provides:** `which`, `sigmaos-which`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** stable

**Test evidence:** cargo test: 8 unit tests green; verified vs debianutils which 2.23; clippy -D warnings clean; fmt clean

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** --read-alias/--skip-alias (bash integration); tilde expansion; non-PATH env

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
