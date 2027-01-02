# SigmaOS-debian-compat

Debian application compatibility layer for SigmaOS: LSB compliance, multiarch library path mapping, ldconfig shim generation, and runtime link compatibility checks.

**Status:** Stable · stability `stable` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `debian-app-compat`, `lsb-compat`, `multiarch-paths`
- **Depends on:** none declared
- **Test evidence:** `Unit tested (AAA pattern); tests/build-deb.sh: dpkg-deb pack + --help`
- **Next milestone:** ISO integration

## Overview

SigmaOS Debian application compatibility layer — LSB release info, multiarch paths, ldconfig shims, library mapping.

## Packaging

`scripts/build-deb.sh` builds the binary with cargo and packs it as
`sigmaos-debian-compat_<ver>_<arch>.deb` via `dpkg-deb` for the SigmaOS
Debian overlay (`SigmaOS-pkgs-deb`, suite `trixie-sigmaos`). Depends:
`libc6`. `tests/build-deb.sh` verifies the package. Flags: `--debug`,
`--output=DIR`, `--version=VER` (default `0.1.0-1` from `Cargo.toml`).

## Usage

```sh
cargo run -- sigmaos-debian-compat --help
```

Part of the SigmaOS component fleet. See the repository wiki for documentation.

## What's next

- Declared next milestone: ISO integration
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-debian-compat)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
