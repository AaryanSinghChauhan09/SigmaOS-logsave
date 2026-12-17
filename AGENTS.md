# AGENTS.md — SigmaOS-logsave

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only.
- Single `main` branch; tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.

## Component notes

- logsave(1)-compatible command logger (e2fsprogs style): runs a
  command, writes its stdout to `LOGFILE`, and a typescript copy with
  a start-time header to `LOGFILE.typescript` — the same pair
  mke2fs/dumpe2fs progress output produces.

## Repository Skill

- Read `.agents/skills/sigmaos-logsave-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
