//! consumers-old-io-lib-fifo-guard: `mk encode --out` writes through
//! `mnemonic_io_lib::write::write_private`, which since 0.1.7 refuses a FIFO
//! other users could have opened (and another user's FIFO or device; those two
//! need a second user, and the library's own tests hold them).

#![cfg(unix)]

use std::ffi::CString;
use std::io::Read;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::process::Command;

use assert_cmd::cargo::CommandCargoExt;

const X: &str = "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V";

/// Run `mk encode --out <fifo of mode>` with a reader already open; returns the
/// exit code, stderr and what the reader got.
fn encode_into_fifo(mode: u32) -> (Option<i32>, String, String) {
    let d = tempfile::tempdir().unwrap();
    let fifo = d.path().join("card.fifo");
    let c = CString::new(fifo.as_os_str().as_bytes()).unwrap();
    // SAFETY: `c` is a NUL-terminated path that outlives the call.
    assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
    std::fs::set_permissions(&fifo, std::fs::Permissions::from_mode(mode)).unwrap();
    // Non-blocking, so neither this open nor a refusal can hang the test.
    let mut reader = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(Path::new(&fifo))
        .unwrap();
    let o = Command::cargo_bin("mk")
        .unwrap()
        .args([
            "encode",
            "--xpub",
            X,
            "--origin-path",
            "m/84'/0'/0'",
            "--origin-fingerprint",
            "73c5da0a",
            "--policy-id-stub",
            "00000000",
            "--out",
        ])
        .arg(&fifo)
        .output()
        .unwrap();
    let mut got = String::new();
    let _ = reader.read_to_string(&mut got);
    (o.status.code(), String::from_utf8(o.stderr).unwrap(), got)
}

#[test]
fn consumers_old_io_lib_fifo_guard_refuses_a_shared_fifo() {
    let (code, stderr, got) = encode_into_fifo(0o644);
    assert_eq!(code, Some(32), "{stderr}");
    assert!(
        stderr.contains(
            "a FIFO other users could have opened (mode 644): use a new FIFO made with \
             mkfifo -m 600"
        ),
        "{stderr}"
    );
    assert_eq!(got, "", "nothing may reach the FIFO");
}

#[test]
fn consumers_old_io_lib_fifo_guard_control_private_fifo_gets_the_card() {
    let (code, stderr, got) = encode_into_fifo(0o600);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(got.starts_with("mk1qp"), "{got}");
}
