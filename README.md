# SigmaOS-debian-compat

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

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
