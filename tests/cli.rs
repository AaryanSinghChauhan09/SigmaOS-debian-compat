// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn help_prints_usage_and_succeeds() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-debian-compat");

    // Act
    let out = Command::new(bin).arg("--help").output().expect("spawn bin");

    // Assert
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("sigmaos-debian-compat"));
}

#[test]
fn lsb_release_and_multiarch_emit_expected_fields() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-debian-compat");

    // Act
    let lsb = Command::new(bin)
        .args(["lsb-release", "debian", "13"])
        .output()
        .expect("spawn lsb-release");
    let multi = Command::new(bin)
        .args(["multiarch", "amd64"])
        .output()
        .expect("spawn multiarch");
    let ldconf = Command::new(bin)
        .arg("ldconf")
        .output()
        .expect("spawn ldconf");

    // Assert
    assert!(lsb.status.success());
    let lsb_out = String::from_utf8_lossy(&lsb.stdout);
    assert!(lsb_out.contains("trixie"), "lsb={lsb_out}");
    assert!(multi.status.success());
    let multi_out = String::from_utf8_lossy(&multi.stdout);
    assert!(multi_out.contains("x86_64-linux-gnu"), "multi={multi_out}");
    assert!(ldconf.status.success());
    assert!(!ldconf.stdout.is_empty());
}

#[test]
fn invalid_distro_and_empty_check_deps_fail_fast() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-debian-compat");

    // Act
    let bad_distro = Command::new(bin)
        .args(["lsb-release", "unknown", "1"])
        .output()
        .expect("spawn bad distro");
    let empty_deps = Command::new(bin)
        .arg("check-deps")
        .output()
        .expect("spawn check-deps");

    // Assert
    assert_eq!(bad_distro.status.code(), Some(1));
    assert_eq!(empty_deps.status.code(), Some(1));
}
