# SigmaOS-debian-compat

Debian application compatibility layer for SigmaOS: LSB compliance, multiarch library path mapping, ldconfig shim generation, and runtime link compatibility checks.

## Overview

`SigmaOS-debian-compat` — Debian application compatibility layer for SigmaOS: LSB compliance, multiarch library path mapping, ldconfig shim generation, and runtime link compatibility checks. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry

## Debian-track readiness

Ships as a `sigmaos-*` `.deb` in the `trixie-sigmaos` apt overlay
(`scripts/build-deb.sh`, `deb-lintian` CI gate). Open release gates —
signed publish via `SigmaOS-pkgs-deb`, HTTPS hosting via
`SIGMAOS_DEB_REPO_URL`, installed-system `apt install` +
piuparts/autopkgtest verification — are tracked in `STATUS.md`
"Debian-track readiness". Fleet release checklist: SigmaOS-meta
`STATUS.md` "Debian-edition readiness".

## Maintenance & R&D (Debian-like stability)

- Track Debian `lsb-release`/multiarch/ldconfig stable behavior and backport safe compatibility-shim semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every LSB/multiarch path vs. Debian reference, with exit-code fidelity notes.
- Regression watch: run compat checks on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible ldconfig shim generation and deterministic library-path mapping for bit-identical runtime environments.
