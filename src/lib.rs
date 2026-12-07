// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS Debian application compatibility layer.
//!
//! Provides:
//! - LSB (Linux Standard Base) release data generation for `lsb_release` compatibility
//! - Debian multiarch library path mapping (amd64, i386, arm64, armhf triples)
//! - ldconfig `.conf` snippet generation for Debian library search paths
//! - ELF interpreter path mapping (Debian dynamic linker paths → Arch paths)
//! - Debian OS-release field generation
//! - Shared library name remapping (Debian SONAME → Arch package)
//!
//! These facilities let Debian applications that probe `/etc/debian_version`,
//! `lsb_release`, or standard multiarch paths function correctly on SigmaOS.

#![forbid(unsafe_code)]
#![deny(clippy::all)]

use std::fmt;

/// Errors from the compatibility layer.
#[derive(Debug, thiserror::Error)]
pub enum CompatError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("unsupported architecture: {0}")]
    UnsupportedArch(String),
    #[error("unknown Debian release codename: {0}")]
    UnknownCodename(String),
}

// ── LSB release data ─────────────────────────────────────────────────────────

/// A Debian/LSB release represented for compatibility purposes.
///
/// When SigmaOS ships Debian applications, tools like `lsb_release -a` or
/// `dpkg --print-architecture` must return values the app recognises.  This
/// struct models the values SigmaOS should expose when running in a
/// Debian-compatibility context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LsbRelease {
    /// Distributor ID, e.g. `Debian` or `Ubuntu`.
    pub distributor_id: String,
    /// Human-readable description, e.g. `Debian GNU/Linux 12 (bookworm)`.
    pub description: String,
    /// Release number, e.g. `12`.
    pub release: String,
    /// Codename, e.g. `bookworm`.
    pub codename: String,
}

impl LsbRelease {
    /// Return the LSB release for a Debian stable version by its major number.
    pub fn debian(major: u32) -> Result<Self, CompatError> {
        let (codename, desc) = match major {
            10 => ("buster", "Debian GNU/Linux 10 (buster)"),
            11 => ("bullseye", "Debian GNU/Linux 11 (bullseye)"),
            12 => ("bookworm", "Debian GNU/Linux 12 (bookworm)"),
            13 => ("trixie", "Debian GNU/Linux 13 (trixie)"),
            _ => return Err(CompatError::UnknownCodename(major.to_string())),
        };
        Ok(Self {
            distributor_id: "Debian".to_string(),
            description: desc.to_string(),
            release: major.to_string(),
            codename: codename.to_string(),
        })
    }

    /// Return the LSB release for an Ubuntu LTS version by its `YY.MM` string.
    pub fn ubuntu(release: &str) -> Result<Self, CompatError> {
        let codename = match release {
            "20.04" => "focal",
            "22.04" => "jammy",
            "24.04" => "noble",
            other => return Err(CompatError::UnknownCodename(other.to_string())),
        };
        Ok(Self {
            distributor_id: "Ubuntu".to_string(),
            description: format!("Ubuntu {release} LTS"),
            release: release.to_string(),
            codename: codename.to_string(),
        })
    }

    /// Render the `/etc/lsb-release` file content.
    pub fn to_lsb_release_file(&self) -> String {
        format!(
            "DISTRIB_ID={}\nDISTRIB_RELEASE={}\nDISTRIB_CODENAME={}\nDISTRIB_DESCRIPTION=\"{}\"\n",
            self.distributor_id, self.release, self.codename, self.description
        )
    }

    /// Render the `lsb_release -a` output.
    pub fn to_lsb_release_output(&self) -> String {
        format!(
            "No LSB modules are available.\nDistributor ID:\t{}\nDescription:\t{}\nRelease:\t{}\nCodename:\t{}\n",
            self.distributor_id, self.description, self.release, self.codename
        )
    }

    /// Render `/etc/os-release` compatible content for a Debian compat context.
    pub fn to_os_release(&self) -> String {
        format!(
            "PRETTY_NAME=\"{}\"\nNAME=\"{}\"\nVERSION_ID=\"{}\"\nVERSION=\"{} ({})\"\nID={}\nID_LIKE=debian\nHOME_URL=\"https://www.debian.org/\"\nSUPPORT_URL=\"https://www.debian.org/support\"\nBUG_REPORT_URL=\"https://bugs.debian.org/\"\n",
            self.description,
            self.distributor_id,
            self.release,
            self.release,
            self.codename,
            self.distributor_id.to_lowercase(),
        )
    }
}

impl fmt::Display for LsbRelease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} ({})",
            self.distributor_id, self.release, self.codename
        )
    }
}

// ── Multiarch support ─────────────────────────────────────────────────────────

/// A Debian multiarch GNU triple.
///
/// Debian uses multiarch tuples like `x86_64-linux-gnu` as subdirectory names
/// under `/usr/lib` and `/lib`.  This enum enumerates the ones most commonly
/// encountered in Debian packages shipped for SigmaOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiarchTriple {
    /// `x86_64-linux-gnu` — primary 64-bit x86
    X86_64,
    /// `i386-linux-gnu` — 32-bit x86
    I386,
    /// `aarch64-linux-gnu` — 64-bit ARM
    Aarch64,
    /// `arm-linux-gnueabihf` — 32-bit ARM hard-float
    ArmHf,
    /// `riscv64-linux-gnu`
    RiscV64,
    /// `s390x-linux-gnu`
    S390x,
    /// `powerpc64le-linux-gnu`
    Ppc64le,
    /// `mipsel-linux-gnu`
    MipsEl,
}

impl MultiarchTriple {
    /// Parse a Debian architecture string (e.g. `amd64`) into a multiarch triple.
    pub fn from_deb_arch(arch: &str) -> Result<Self, CompatError> {
        match arch.trim().to_lowercase().as_str() {
            "amd64" | "x86_64" => Ok(Self::X86_64),
            "i386" | "i686" => Ok(Self::I386),
            "arm64" | "aarch64" => Ok(Self::Aarch64),
            "armhf" | "armv7l" => Ok(Self::ArmHf),
            "riscv64" => Ok(Self::RiscV64),
            "s390x" => Ok(Self::S390x),
            "ppc64el" | "ppc64le" => Ok(Self::Ppc64le),
            "mipsel" => Ok(Self::MipsEl),
            other => Err(CompatError::UnsupportedArch(other.to_string())),
        }
    }

    /// Return the GNU triple string used as a path component, e.g. `x86_64-linux-gnu`.
    pub fn gnu_triple(&self) -> &'static str {
        match self {
            Self::X86_64 => "x86_64-linux-gnu",
            Self::I386 => "i386-linux-gnu",
            Self::Aarch64 => "aarch64-linux-gnu",
            Self::ArmHf => "arm-linux-gnueabihf",
            Self::RiscV64 => "riscv64-linux-gnu",
            Self::S390x => "s390x-linux-gnu",
            Self::Ppc64le => "powerpc64le-linux-gnu",
            Self::MipsEl => "mipsel-linux-gnu",
        }
    }

    /// Return the Debian architecture name, e.g. `amd64`.
    pub fn deb_arch(&self) -> &'static str {
        match self {
            Self::X86_64 => "amd64",
            Self::I386 => "i386",
            Self::Aarch64 => "arm64",
            Self::ArmHf => "armhf",
            Self::RiscV64 => "riscv64",
            Self::S390x => "s390x",
            Self::Ppc64le => "ppc64el",
            Self::MipsEl => "mipsel",
        }
    }

    /// Return the Arch Linux architecture name, e.g. `x86_64`.
    pub fn arch_arch(&self) -> &'static str {
        match self {
            Self::X86_64 => "x86_64",
            Self::I386 => "i686",
            Self::Aarch64 => "aarch64",
            Self::ArmHf => "armv7h",
            Self::RiscV64 => "riscv64",
            Self::S390x => "s390x",
            Self::Ppc64le => "ppc64le",
            Self::MipsEl => "mips",
        }
    }

    /// Return the library search paths a Debian binary linked against this
    /// triple expects to find at runtime.
    pub fn lib_search_paths(&self) -> Vec<String> {
        let triple = self.gnu_triple();
        vec![
            format!("/usr/lib/{triple}"),
            format!("/lib/{triple}"),
            "/usr/lib".to_string(),
            "/lib".to_string(),
        ]
    }

    /// Return the ELF dynamic linker path Debian uses for this architecture.
    pub fn deb_dynamic_linker(&self) -> &'static str {
        match self {
            Self::X86_64 => "/lib64/ld-linux-x86-64.so.2",
            Self::I386 => "/lib/ld-linux.so.2",
            Self::Aarch64 => "/lib/ld-linux-aarch64.so.1",
            Self::ArmHf => "/lib/ld-linux-armhf.so.3",
            Self::RiscV64 => "/lib/ld-linux-riscv64-lp64d.so.1",
            Self::S390x => "/lib/ld64.so.1",
            Self::Ppc64le => "/lib64/ld64.so.2",
            Self::MipsEl => "/lib/ld.so.1",
        }
    }

    /// Return the Arch Linux dynamic linker path for this architecture.
    ///
    /// On Arch, the dynamic linker lives under `/lib` (a symlink to `/usr/lib`).
    /// The actual file path differs from Debian's `/lib64/...` conventions.
    pub fn arch_dynamic_linker(&self) -> &'static str {
        match self {
            Self::X86_64 => "/lib64/ld-linux-x86-64.so.2",
            Self::I386 => "/lib/ld-linux.so.2",
            Self::Aarch64 => "/lib/ld-linux-aarch64.so.1",
            Self::ArmHf => "/lib/ld-linux-armhf.so.3",
            Self::RiscV64 => "/lib/ld-linux-riscv64-lp64d.so.1",
            Self::S390x => "/lib/ld64.so.1",
            Self::Ppc64le => "/lib64/ld64.so.2",
            Self::MipsEl => "/lib/ld.so.1",
        }
    }
}

impl fmt::Display for MultiarchTriple {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.gnu_triple())
    }
}

// ── ldconfig snippet generation ───────────────────────────────────────────────

/// Generate an `/etc/ld.so.conf.d/` snippet that adds Debian multiarch paths
/// to the dynamic linker search path on an Arch Linux system.
///
/// This lets Arch's dynamic linker find libraries that Debian packages install
/// under `/usr/lib/<triple>` (e.g. from a debootstrap chroot or `alien`-converted package).
pub fn generate_ldconf_snippet(triple: MultiarchTriple) -> String {
    let t = triple.gnu_triple();
    format!(
        "# Debian multiarch library paths for {t}\n# Generated by sigmaos-debian-compat\n/usr/lib/{t}\n/lib/{t}\n"
    )
}

/// Generate a complete `/etc/ld.so.conf.d/sigmaos-debian-multiarch.conf` that
/// covers the most common Debian multiarch triples used by amd64 systems
/// (amd64 + i386 for 32-bit app support).
pub fn generate_multiarch_ldconf() -> String {
    let mut out = String::new();
    out.push_str("# SigmaOS Debian multiarch compatibility\n");
    out.push_str("# Enables Debian applications to find their libraries.\n");
    out.push_str("# Generated by sigmaos-debian-compat — do not edit manually.\n\n");
    for triple in &[
        MultiarchTriple::X86_64,
        MultiarchTriple::I386,
        MultiarchTriple::Aarch64,
        MultiarchTriple::ArmHf,
    ] {
        out.push_str(&generate_ldconf_snippet(*triple));
        out.push('\n');
    }
    out
}

// ── Debian package → Arch file ownership table ───────────────────────────────

/// A mapping from a Debian package name and file path to the Arch Linux
/// package that owns the equivalent file.
///
/// This is used by the compat layer to report which Arch packages need to be
/// installed when a Debian application requires a specific file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMapping {
    /// The Debian package that would normally provide this file.
    pub deb_package: &'static str,
    /// The file path as it appears in the Debian package.
    pub deb_path: &'static str,
    /// The Arch Linux package that provides the equivalent file.
    pub arch_package: &'static str,
    /// The file path on an Arch Linux system (may differ from `deb_path`).
    pub arch_path: &'static str,
}

/// Return the well-known Debian-path → Arch-path file ownership table for
/// the most commonly needed library files.
pub fn debian_to_arch_file_map() -> &'static [FileMapping] {
    &[
        FileMapping {
            deb_package: "libc6",
            deb_path: "/lib/x86_64-linux-gnu/libc.so.6",
            arch_package: "glibc",
            arch_path: "/usr/lib/libc.so.6",
        },
        FileMapping {
            deb_package: "libc6",
            deb_path: "/lib64/ld-linux-x86-64.so.2",
            arch_package: "glibc",
            arch_path: "/lib64/ld-linux-x86-64.so.2",
        },
        FileMapping {
            deb_package: "libssl3",
            deb_path: "/usr/lib/x86_64-linux-gnu/libssl.so.3",
            arch_package: "openssl",
            arch_path: "/usr/lib/libssl.so.3",
        },
        FileMapping {
            deb_package: "libssl3",
            deb_path: "/usr/lib/x86_64-linux-gnu/libcrypto.so.3",
            arch_package: "openssl",
            arch_path: "/usr/lib/libcrypto.so.3",
        },
        FileMapping {
            deb_package: "zlib1g",
            deb_path: "/lib/x86_64-linux-gnu/libz.so.1",
            arch_package: "zlib",
            arch_path: "/usr/lib/libz.so.1",
        },
        FileMapping {
            deb_package: "libglib2.0-0",
            deb_path: "/usr/lib/x86_64-linux-gnu/libglib-2.0.so.0",
            arch_package: "glib2",
            arch_path: "/usr/lib/libglib-2.0.so.0",
        },
        FileMapping {
            deb_package: "libgtk-3-0",
            deb_path: "/usr/lib/x86_64-linux-gnu/libgtk-3.so.0",
            arch_package: "gtk3",
            arch_path: "/usr/lib/libgtk-3.so.0",
        },
        FileMapping {
            deb_package: "libcurl4",
            deb_path: "/usr/lib/x86_64-linux-gnu/libcurl.so.4",
            arch_package: "curl",
            arch_path: "/usr/lib/libcurl.so.4",
        },
        FileMapping {
            deb_package: "libdbus-1-3",
            deb_path: "/lib/x86_64-linux-gnu/libdbus-1.so.3",
            arch_package: "dbus",
            arch_path: "/usr/lib/libdbus-1.so.3",
        },
        FileMapping {
            deb_package: "libsystemd0",
            deb_path: "/lib/x86_64-linux-gnu/libsystemd.so.0",
            arch_package: "systemd-libs",
            arch_path: "/usr/lib/libsystemd.so.0",
        },
        FileMapping {
            deb_package: "libfreetype6",
            deb_path: "/usr/lib/x86_64-linux-gnu/libfreetype.so.6",
            arch_package: "freetype2",
            arch_path: "/usr/lib/libfreetype.so.6",
        },
        FileMapping {
            deb_package: "libfontconfig1",
            deb_path: "/usr/lib/x86_64-linux-gnu/libfontconfig.so.1",
            arch_package: "fontconfig",
            arch_path: "/usr/lib/libfontconfig.so.1",
        },
        FileMapping {
            deb_package: "libx11-6",
            deb_path: "/usr/lib/x86_64-linux-gnu/libX11.so.6",
            arch_package: "libx11",
            arch_path: "/usr/lib/libX11.so.6",
        },
        FileMapping {
            deb_package: "libpulse0",
            deb_path: "/usr/lib/x86_64-linux-gnu/libpulse.so.0",
            arch_package: "libpulse",
            arch_path: "/usr/lib/libpulse.so.0",
        },
    ]
}

/// Look up the Arch package that provides the Arch equivalent of a Debian
/// shared library file.  Returns `None` if the mapping is not known.
pub fn arch_package_for_deb_file(deb_path: &str) -> Option<&'static FileMapping> {
    debian_to_arch_file_map()
        .iter()
        .find(|m| m.deb_path == deb_path)
}

// ── Debian version file helpers ───────────────────────────────────────────────

/// Return the content of `/etc/debian_version` for a given Debian major version.
pub fn debian_version_file(major: u32) -> String {
    // Debian stable releases use "N.0" for the initial release, then "N.X".
    format!("{major}.0\n")
}

/// Return the content of `/etc/debian_version` for Debian stable (bookworm).
pub fn debian_version_file_stable() -> String {
    debian_version_file(12)
}

// ── Compatibility report ──────────────────────────────────────────────────────

/// A compatibility check result for a single dependency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompatCheck {
    /// The Debian package or library name that was checked.
    pub name: String,
    /// Whether the dependency is satisfied on the host Arch system.
    pub satisfied: bool,
    /// The Arch package that satisfies (or would satisfy) this dependency.
    pub arch_package: Option<String>,
    /// Human-readable note.
    pub note: String,
}

impl fmt::Display for CompatCheck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = if self.satisfied { "OK" } else { "MISSING" };
        write!(f, "[{status}] {}", self.name)?;
        if let Some(ref pkg) = self.arch_package {
            write!(f, " → {pkg}")?;
        }
        if !self.note.is_empty() {
            write!(f, " ({})", self.note)?;
        }
        Ok(())
    }
}

/// Check whether a list of Debian package names are likely available on an
/// Arch system, using the static mapping table.
///
/// This is a *static* check only — it does not invoke `pacman -Q` and does not
/// require a running system.  For a live check, use `sigmaos-deb-to-pkg`'s
/// runtime dependency scanner.
pub fn check_deb_deps_static(deb_packages: &[&str]) -> Vec<CompatCheck> {
    use crate::deb_to_pkg_name_map as map;
    deb_packages
        .iter()
        .map(|&dep| {
            let arch_name = map(dep);
            let known = arch_name != dep; // remapped means we have a known mapping
            CompatCheck {
                name: dep.to_string(),
                satisfied: known,
                arch_package: if known {
                    Some(arch_name.to_string())
                } else {
                    None
                },
                note: if known {
                    format!("maps to Arch package '{arch_name}'")
                } else {
                    "no static mapping; install manually or via sigmaos-deb-to-pkg".to_string()
                },
            }
        })
        .collect()
}

/// Internal: map a Debian package name to its Arch equivalent (best-effort,
/// static lookup).  Returns the input unchanged if unknown.
fn deb_to_pkg_name_map(name: &str) -> &str {
    // Delegate to the deb-to-pkg crate's mapping for the common cases we know.
    // This is a copy of the most common mappings to avoid a crate dependency.
    match name {
        "libc6" => "glibc",
        "libgcc-s1" | "libgcc1" => "gcc-libs",
        "libstdc++6" => "gcc-libs",
        "libssl3" | "libssl1.1" => "openssl",
        "zlib1g" => "zlib",
        "libglib2.0-0" => "glib2",
        "libgtk-3-0" => "gtk3",
        "libgtk-4-1" => "gtk4",
        "libgdk-pixbuf2.0-0" => "gdk-pixbuf2",
        "libpango-1.0-0" => "pango",
        "libcairo2" => "cairo",
        "libfreetype6" => "freetype2",
        "libfontconfig1" => "fontconfig",
        "libx11-6" => "libx11",
        "libxext6" => "libxext",
        "libcurl4" => "curl",
        "libdbus-1-3" => "dbus",
        "libsystemd0" => "systemd-libs",
        "libudev1" => "systemd-libs",
        "libpulse0" => "libpulse",
        "libpipewire-0.3-0" => "pipewire",
        "python3" => "python",
        "libbz2-1.0" => "bzip2",
        "liblzma5" => "xz",
        "libzstd1" => "zstd",
        "libpcre2-8-0" => "pcre2",
        "ca-certificates" => "ca-certificates",
        "lsb-release" => "lsb-release",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── LsbRelease ────────────────────────────────────────────────────────────

    #[test]
    fn debian_bookworm_release() {
        let r = LsbRelease::debian(12).unwrap();
        assert_eq!(r.distributor_id, "Debian");
        assert_eq!(r.codename, "bookworm");
        assert_eq!(r.release, "12");
    }

    #[test]
    fn debian_unknown_version_errors() {
        assert!(LsbRelease::debian(99).is_err());
    }

    #[test]
    fn ubuntu_focal_release() {
        let r = LsbRelease::ubuntu("20.04").unwrap();
        assert_eq!(r.distributor_id, "Ubuntu");
        assert_eq!(r.codename, "focal");
    }

    #[test]
    fn lsb_release_file_content() {
        let r = LsbRelease::debian(12).unwrap();
        let content = r.to_lsb_release_file();
        assert!(content.contains("DISTRIB_ID=Debian"));
        assert!(content.contains("DISTRIB_CODENAME=bookworm"));
        assert!(content.contains("DISTRIB_RELEASE=12"));
    }

    #[test]
    fn os_release_has_id_like_debian() {
        let r = LsbRelease::debian(12).unwrap();
        let content = r.to_os_release();
        assert!(content.contains("ID_LIKE=debian"));
    }

    #[test]
    fn lsb_release_display() {
        let r = LsbRelease::debian(11).unwrap();
        assert_eq!(r.to_string(), "Debian 11 (bullseye)");
    }

    // ── MultiarchTriple ───────────────────────────────────────────────────────

    #[test]
    fn multiarch_amd64() {
        let t = MultiarchTriple::from_deb_arch("amd64").unwrap();
        assert_eq!(t.gnu_triple(), "x86_64-linux-gnu");
        assert_eq!(t.deb_arch(), "amd64");
        assert_eq!(t.arch_arch(), "x86_64");
    }

    #[test]
    fn multiarch_i386() {
        let t = MultiarchTriple::from_deb_arch("i386").unwrap();
        assert_eq!(t.gnu_triple(), "i386-linux-gnu");
    }

    #[test]
    fn multiarch_arm64() {
        let t = MultiarchTriple::from_deb_arch("arm64").unwrap();
        assert_eq!(t.gnu_triple(), "aarch64-linux-gnu");
    }

    #[test]
    fn multiarch_unsupported_errors() {
        assert!(MultiarchTriple::from_deb_arch("sparc").is_err());
    }

    #[test]
    fn multiarch_lib_paths() {
        let t = MultiarchTriple::X86_64;
        let paths = t.lib_search_paths();
        assert!(paths.iter().any(|p| p.contains("x86_64-linux-gnu")));
        assert!(paths.contains(&"/usr/lib".to_string()));
    }

    #[test]
    fn dynamic_linker_x86_64() {
        let t = MultiarchTriple::X86_64;
        assert_eq!(t.deb_dynamic_linker(), "/lib64/ld-linux-x86-64.so.2");
        // Arch and Debian use the same path for x86_64
        assert_eq!(t.arch_dynamic_linker(), t.deb_dynamic_linker());
    }

    // ── ldconf snippet ────────────────────────────────────────────────────────

    #[test]
    fn ldconf_snippet_contains_triple() {
        let snippet = generate_ldconf_snippet(MultiarchTriple::X86_64);
        assert!(snippet.contains("x86_64-linux-gnu"));
        assert!(snippet.contains("/usr/lib/x86_64-linux-gnu"));
        assert!(snippet.contains("/lib/x86_64-linux-gnu"));
    }

    #[test]
    fn multiarch_ldconf_covers_i386() {
        let conf = generate_multiarch_ldconf();
        assert!(conf.contains("i386-linux-gnu"));
    }

    // ── file mapping ──────────────────────────────────────────────────────────

    #[test]
    fn file_map_libc6() {
        let m = arch_package_for_deb_file("/lib/x86_64-linux-gnu/libc.so.6").unwrap();
        assert_eq!(m.arch_package, "glibc");
    }

    #[test]
    fn file_map_unknown_returns_none() {
        assert!(arch_package_for_deb_file("/usr/lib/nonexistent.so").is_none());
    }

    // ── debian_version_file ───────────────────────────────────────────────────

    #[test]
    fn debian_version_file_format() {
        let v = debian_version_file(12);
        assert_eq!(v.trim(), "12.0");
    }

    #[test]
    fn debian_version_file_stable_is_bookworm() {
        let v = debian_version_file_stable();
        assert!(v.starts_with("12."));
    }

    // ── compat check ──────────────────────────────────────────────────────────

    #[test]
    fn compat_check_known_dep() {
        let results = check_deb_deps_static(&["libc6"]);
        assert_eq!(results.len(), 1);
        assert!(results[0].satisfied);
        assert_eq!(results[0].arch_package.as_deref(), Some("glibc"));
    }

    #[test]
    fn compat_check_unknown_dep() {
        let results = check_deb_deps_static(&["libobscure-1337"]);
        assert_eq!(results.len(), 1);
        assert!(!results[0].satisfied);
        assert!(results[0].arch_package.is_none());
    }

    #[test]
    fn compat_check_mixed() {
        let results = check_deb_deps_static(&["libc6", "libssl3", "libobscure-1337"]);
        let satisfied: usize = results.iter().filter(|r| r.satisfied).count();
        assert_eq!(satisfied, 2);
    }

    #[test]
    fn compat_check_display() {
        let r = CompatCheck {
            name: "libc6".to_string(),
            satisfied: true,
            arch_package: Some("glibc".to_string()),
            note: "maps to Arch package 'glibc'".to_string(),
        };
        let s = r.to_string();
        assert!(s.contains("[OK]"));
        assert!(s.contains("libc6"));
        assert!(s.contains("glibc"));
    }
}
