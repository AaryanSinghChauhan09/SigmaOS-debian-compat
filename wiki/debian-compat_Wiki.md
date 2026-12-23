# SigmaOS-debian-compat Component Wiki

Debian application compatibility layer for SigmaOS: LSB compliance, multiarch library path mapping, ldconfig shim generation, and runtime link compatibility checks

## Overview

SigmaOS-debian-compat is a SigmaOS component. **Language:** rust · **Tier:** 2 · **Stability:** stable

**Provides:** `debian-app-compat`, `lsb-compat`, `multiarch-paths`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** Production

**Test evidence:** Unit tested (AAA pattern); tests/build-deb.sh: dpkg-deb pack + --help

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

**Next milestone:** ISO integration

## Maintenance & R&D (Debian-like stability)

- Track Debian `lsb-release`/multiarch/ldconfig stable behavior and backport safe compatibility-shim semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every LSB/multiarch path vs. Debian reference, with exit-code fidelity notes.
- Regression watch: run compat checks on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible ldconfig shim generation and deterministic library-path mapping for bit-identical runtime environments.

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
