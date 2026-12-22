# SigmaOS-which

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
