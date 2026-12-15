// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-debian-compat — Debian application compatibility manager for SigmaOS.
//!
//! Usage:
//!   sigmaos-debian-compat lsb-release [debian|ubuntu] [VERSION]
//!   sigmaos-debian-compat multiarch <deb-arch>
//!   sigmaos-debian-compat ldconf
//!   sigmaos-debian-compat check-deps <pkg1> [pkg2 ...]

#![forbid(unsafe_code)]

use std::process;

use sigmaos_debian_compat::{
    check_deb_deps_static, generate_multiarch_ldconf, LsbRelease, MultiarchTriple,
};

const USAGE: &str = "sigmaos-debian-compat — Debian application compatibility for SigmaOS";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.as_slice() {
        [] => usage(),
        [h] if h == "--help" || h == "-h" => help(),

        // lsb-release debian 12
        [cmd, distro, version] if cmd == "lsb-release" => match distro.to_lowercase().as_str() {
            "debian" => {
                let major: u32 = version.parse().unwrap_or_else(|_| {
                    eprintln!("error: Debian version must be an integer (e.g. 12)");
                    process::exit(1);
                });
                let r = LsbRelease::debian(major).unwrap_or_else(|e| {
                    eprintln!("error: {e}");
                    process::exit(1);
                });
                print!("{}", r.to_lsb_release_output());
            }
            "ubuntu" => {
                let r = LsbRelease::ubuntu(version).unwrap_or_else(|e| {
                    eprintln!("error: {e}");
                    process::exit(1);
                });
                print!("{}", r.to_lsb_release_output());
            }
            other => {
                eprintln!("error: unknown distro '{other}'; use 'debian' or 'ubuntu'");
                process::exit(1);
            }
        },

        // multiarch amd64
        [cmd, arch] if cmd == "multiarch" => {
            let triple = MultiarchTriple::from_deb_arch(arch).unwrap_or_else(|e| {
                eprintln!("error: {e}");
                process::exit(1);
            });
            println!("GNU triple:        {}", triple.gnu_triple());
            println!("Debian arch:       {}", triple.deb_arch());
            println!("Arch Linux arch:   {}", triple.arch_arch());
            println!("Deb dynamic linker: {}", triple.deb_dynamic_linker());
            println!("Arch dynamic linker: {}", triple.arch_dynamic_linker());
            println!("Library search paths:");
            for path in triple.lib_search_paths() {
                println!("  {path}");
            }
        }

        // ldconf
        [cmd] if cmd == "ldconf" => {
            print!("{}", generate_multiarch_ldconf());
        }

        // check-deps libc6 libssl3 ...
        [cmd, rest @ ..] if cmd == "check-deps" => {
            if rest.is_empty() {
                eprintln!("error: check-deps requires at least one package name");
                process::exit(1);
            }
            let deb_names: Vec<&str> = rest.iter().map(|s| s.as_str()).collect();
            let results = check_deb_deps_static(&deb_names);
            let mut any_missing = false;
            for r in &results {
                println!("{r}");
                if !r.satisfied {
                    any_missing = true;
                }
            }
            if any_missing {
                process::exit(1);
            }
        }

        _ => usage(),
    }
}
