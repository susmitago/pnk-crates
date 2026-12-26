// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 davdxpx

//! What `pnk-check` prints for a person, and that everything else stays JSON.

use std::process::{Command, Output};

fn pnk_check(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pnk-check"))
        .args(args)
        .output()
        .expect("pnk-check runs")
}

#[test]
fn help_and_version_are_no_errors() {
    for flag in ["--help", "-h"] {
        let out = pnk_check(&[flag]);
        assert!(out.status.success(), "{flag}");
        let text = String::from_utf8(out.stdout).unwrap();
        for command in [
            "probe",
            "install",
            "compile-profile",
            "diff-impact",
            "verify-delegations",
            "verify-revocations",
            "verify-cert",
        ] {
            assert!(text.contains(&format!("pnk-check {command} ")), "{flag}: {command}");
        }
    }
    let out = pnk_check(&["--version"]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap().trim_end(),
        concat!("pnk-check ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn a_wrong_call_is_still_a_json_error() {
    for args in [&[][..], &["unknown"], &["probe"], &["probe", "--help"]] {
        let out = pnk_check(args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        assert!(out.stderr.starts_with(b"{"), "{args:?}");
    }
}
