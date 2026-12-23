# AGENTS.md — SigmaOS-which

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Single `main` branch; tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.

## Component notes

- Faithful port of the Debian debianutils `which` POSIX-shell script
  (getopts `as`, dash semantics), not a generic reimplementation.
- getopts: clusters OK; parsing stops at first operand or `--`; `--x`
  is illegal `-`; illegal char -> `Illegal option -X` on stderr
  (unconditional), `Usage: $0 [-as] args` on stdout (silent-gated),
  exit 2. No operands -> exit 1.
- PATH: unset -> dash default; empty -> no elements. Trailing
  `<non-colon>:` gets an extra `:` appended; split on `:` drops one
  trailing empty field; empty element = `.` displayed `./name`;
  display is literal `element/name` (no normalization).
- Match = `-f` (regular file, symlinks followed) && `-x` (access(X_OK)
  via /proc/self/status real uid/gid/groups; ACLs not modeled).
- EPIPE -> exit 141 (SIGPIPE-equivalent); other write errors -> 1.
- Differential-verified: 81/81 scenarios byte-identical vs real
  which.debianutils (stdout/stderr/rc), incl. PATH colon quirks,
  operand/option ordering, root-mode via unshare, SIGPIPE, non-UTF8
  args.

## Repository Skill

- Read `.agents/skills/sigmaos-which-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
