//! FIX_stdio_contract (§6j J2, J3, J4, J6, J8, J10): one test per R row of
//! `design/FIX_stdio_contract.rows.tsv`, named `stdio_r<N>_<what>` as the FIX
//! document's section 6 names them.
//!
//! A row runs exactly as printed in that file (`bash -c`, a fresh empty
//! directory, the `mk` under test first on PATH, stdin `/dev/null`). An R test
//! with an O row runs the O form too and asserts equal stdout, stderr and exit.
//!
//! Platform gates (the FIX document section 6, review I-2): the whole file is
//! Unix only (io-lib detects no redirected stdin or stdout on Windows, and R61's
//! errno text is Unix). The pty rows (R20-R24, R26-R28) drive util-linux
//! `script -qfec` and are Linux only, and fail (not skip) when `script` is
//! missing. R62, R63, R64 and R65 are Linux only (macOS stream aliases are
//! `[mk-out-stream-alias-macos]`, and R62 is unmeasured there). No row counts
//! lines with `wc`.
#![cfg(unix)]

use std::process::{Command, Stdio};

const ROWS: &str = include_str!("../../../design/FIX_stdio_contract.rows.tsv");
const NOTE: &str = "note: stdout is watch-only — public keys only, cannot spend\n";
const DEPRECATED: &str = "note: `mk repair` is deprecated and will be removed in a later release; use `mnemonic repair`, which takes the same mk1 strings and exits the same way.\n";
const J2P_TAIL: &str = "both read stdin, and stdin can be read once. Give `-` once.";
const J2_TAIL: &str =
    "both read stdin, and stdin can be read once. Give `-` to one of them and a file to the other.";

#[derive(Debug, PartialEq, Eq)]
struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

fn row(id: &str) -> Out {
    let cmd = ROWS
        .lines()
        .filter(|l| !l.starts_with('#'))
        .find_map(|l| {
            let (i, c) = l.split_once('\t')?;
            (i == id).then_some(c)
        })
        .unwrap_or_else(|| panic!("no row {id}"));
    run_cmd(cmd)
}

/// Run one command the way every row runs: the pins live here.
fn run_cmd(cmd: &str) -> Out {
    let bin = std::path::PathBuf::from(env!("CARGO_BIN_EXE_mk"));
    let dir = bin.parent().unwrap().to_path_buf();
    let path = format!(
        "{}:{}",
        dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let d = tempfile::tempdir().unwrap();
    let mut bash = Command::new("bash");
    // An exported bash function (BASH_FUNC_mk%%) would shadow the build too.
    for (k, _) in std::env::vars_os() {
        if k.to_string_lossy().starts_with("BASH_FUNC_") {
            bash.env_remove(k);
        }
    }
    let o = bash
        .arg("-c")
        .arg(cmd)
        .current_dir(d.path())
        .env("PATH", path)
        // util-linux script runs the inner command with $SHELL. A user's
        // login shell can reset PATH and select an installed mk instead.
        .env("SHELL", "/bin/bash")
        .env_remove("BASH_ENV")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    Out {
        code: o.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

/// `<J2p>` of the FIX document, with newline.
fn j2p(a: &str, b: &str) -> String {
    format!("error: {a} and {b} {J2P_TAIL}\n")
}

/// `<J2>` of the FIX document, with newline.
fn j2(a: &str, b: &str) -> String {
    format!("error: {a} and {b} {J2_TAIL}\n")
}

fn refused(r: &Out, stderr: &str) {
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(r.stdout, "", "{r:?}");
    assert_eq!(r.stderr, stderr, "{r:?}");
}

fn json_usage(message: &str) -> String {
    format!(
        "{{\"error\":{{\"details\":null,\"exit_code\":64,\"kind\":\"UsageError\",\"message\":\"{message}\"}},\"schema_version\":1}}\n"
    )
}

fn assert_decodes(r: &Out) {
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.stdout.starts_with("xpub:"), "{r:?}");
}

// ---- J2 two `-` ----

#[test]
fn stdio_r1_decode_dash_dash_refused() {
    refused(
        &row("R1"),
        &j2p("the first positional", "the second positional"),
    );
}

#[test]
fn stdio_r2_in_dash_and_dash_refused() {
    refused(&row("R2"), &j2p("--in", "the first positional"));
}

#[test]
fn stdio_r3_inspect_dash_dash_refused() {
    refused(
        &row("R3"),
        &j2p("the first positional", "the second positional"),
    );
}

#[test]
fn stdio_r4_verify_dash_dash_refused() {
    refused(
        &row("R4"),
        &j2p("the first positional", "the second positional"),
    );
}

#[test]
fn stdio_r5_address_dash_dash_refused() {
    refused(
        &row("R5"),
        &j2p("the first positional", "the second positional"),
    );
}

#[test]
fn stdio_r6_derive_dash_dash_refused() {
    refused(
        &row("R6"),
        &j2p("the first positional", "the second positional"),
    );
}

#[test]
fn stdio_r7_repair_dash_dash_refused() {
    let want = format!(
        "{}{DEPRECATED}",
        j2p("the first positional", "the second positional")
    );
    refused(&row("R7"), &want);
}

#[test]
fn stdio_r8_dash_places_counted_among_positionals() {
    refused(
        &row("R8"),
        &j2p("the second positional", "the third positional"),
    );
}

#[test]
fn stdio_r9_encode_keys_and_md1_set_dash_refused() {
    refused(&row("R9"), &j2("--keys", "--from-md1-set"));
}

#[test]
fn stdio_r10_encode_in_and_md1_set_dash_refused() {
    refused(&row("R10"), &j2("--in", "--from-md1-set"));
}

#[test]
fn stdio_r11_two_md1_set_dashes_refused() {
    refused(
        &row("R11"),
        &j2("the first --from-md1-set", "the second --from-md1-set"),
    );
}

#[test]
fn stdio_r12_remedy_single_dash_reads_stdin() {
    let r = row("R12");
    assert_decodes(&r);
    assert!(r.stdout.ends_with("remedy exit 0\n"), "{r:?}");
}

#[test]
fn stdio_r13_remedy_file_and_dash_reads_stdin() {
    let r = row("R13");
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.stdout.starts_with("mk1q"), "{r:?}");
    assert!(r.stdout.ends_with("remedy exit 0\n"), "{r:?}");
}

#[test]
fn stdio_r14_mutual_exclusion_before_j2() {
    let r = row("R14");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(r.stdout, "", "{r:?}");
    assert!(
        r.stderr
            .starts_with("error: --in and --keys are mutually exclusive;"),
        "{r:?}"
    );
}

#[test]
fn stdio_r15_j2_before_same_file_guard() {
    let r = row("R15");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(r.stdout, "1\n", "{r:?}");
    assert_eq!(
        r.stderr,
        j2("the first --from-md1-set", "the second --from-md1-set"),
        "{r:?}"
    );
}

#[test]
fn stdio_r16_in_dash_and_second_positional() {
    refused(&row("R16"), &j2p("--in", "the second positional"));
}

#[test]
fn stdio_r17_keys_and_second_md1_set() {
    refused(&row("R17"), &j2("--keys", "the second --from-md1-set"));
}

#[test]
fn stdio_r18_md1_set_ordinals() {
    refused(
        &row("R18"),
        &j2("the second --from-md1-set", "the third --from-md1-set"),
    );
}

#[test]
fn stdio_r19_dash_dash_json_envelope() {
    let r = row("R19");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(
        r.stdout,
        json_usage(
            "the first positional and the second positional both read stdin, and stdin can be read once. Give `-` once."
        ),
        "{r:?}"
    );
    assert_eq!(r.stderr, "", "{r:?}");
}

// ---- J3 terminal hint (pty rows: Linux, util-linux script) ----

#[cfg(target_os = "linux")]
fn one(r: &Out) {
    assert_eq!(r.stdout, "1\n", "{r:?}");
}

#[test]
#[cfg(target_os = "linux")]
fn stdio_r20_tty_hint_spec_row() {
    one(&row("R20"));
}

#[test]
#[cfg(target_os = "linux")]
fn stdio_r21_tty_hint_decode() {
    one(&row("R21"));
}

#[test]
#[cfg(target_os = "linux")]
fn stdio_r22_tty_hint_verify_in_dash() {
    one(&row("R22"));
}

#[test]
#[cfg(target_os = "linux")]
fn stdio_r23_tty_hint_encode_in_dash() {
    one(&row("R23"));
}

#[test]
#[cfg(target_os = "linux")]
fn stdio_r24_tty_hint_md1_set() {
    one(&row("R24"));
}

#[test]
fn stdio_r25_no_hint_off_a_terminal() {
    assert_eq!(row("R25").stdout, "0\n");
}

#[test]
#[cfg(target_os = "linux")]
fn stdio_r26_typed_card_is_shown() {
    one(&row("R26"));
}

#[test]
#[cfg(target_os = "linux")]
fn stdio_r27_dash_dash_refused_before_hint() {
    one(&row("R27"));
}

#[test]
#[cfg(target_os = "linux")]
fn stdio_r28_tty_hint_derive() {
    one(&row("R28"));
}

// ---- J4 BOM ----

#[test]
fn stdio_r30_bom_decode_stdin() {
    let r = row("R30");
    assert_eq!(r, row("O30"));
    assert_decodes(&r);
}

#[test]
fn stdio_r31_bom_decode_in_file_crlf() {
    let r = row("R31");
    assert_eq!(r, row("O31"));
    assert_decodes(&r);
}

#[test]
fn stdio_r32_bom_verify_in_dash() {
    let r = row("R32");
    assert_eq!(r, row("O32"));
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.stdout.starts_with("OK: "), "{r:?}");
}

#[test]
fn stdio_r33_second_bom_kept() {
    let r = row("R33");
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(
        r.stderr,
        "error: invalid HRP (not echoed); an mk1 string starts with mk1\n"
    );
}

#[test]
fn stdio_r34_bom_in_argv_not_removed() {
    let r = row("R34");
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(
        r.stderr,
        "error: invalid HRP (not echoed); an mk1 string starts with mk1\n"
    );
}

#[test]
fn stdio_r35_bom_keys_stdin_unchanged() {
    assert_eq!(row("R35").stdout, "same\n");
}

#[test]
fn stdio_r36_bom_md1_set_stdin_unchanged() {
    assert_eq!(row("R36").stdout, "same\n");
}

#[test]
fn stdio_r37_crlf_blank_lines_unchanged() {
    assert_decodes(&row("R37"));
}

// ---- J6 `--out -` ----

#[test]
fn stdio_r40_out_dash_is_stdout() {
    let r = row("R40");
    assert_eq!(r, row("O40"));
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.stdout.starts_with("mk1q"), "{r:?}");
    assert!(!r.stdout.contains("a file"), "{r:?}");
}

#[test]
fn stdio_r41_out_dash_with_json_refused() {
    let r = row("R41");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(
        r.stdout,
        format!(
            "{}\n",
            json_usage(
                "--out - and --json both write to stdout; give --out FILE, or leave out --out."
            )
        ),
        "{r:?}"
    );
    assert_eq!(r.stderr, "", "{r:?}");
}

#[test]
fn stdio_r42_out_dash_with_keys_dash() {
    let r = row("R42");
    assert_eq!(r, row("O42"));
    assert_eq!(r.code, 0, "{r:?}");
    assert!(!r.stdout.contains("a file"), "{r:?}");
}

#[test]
fn stdio_r43_dot_slash_dash_is_a_file() {
    let r = row("R43");
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(r.stdout, "a file ./- exists\n", "{r:?}");
}

#[test]
fn stdio_r44_vectors_out_dash_is_a_directory() {
    let r = row("R44");
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(r.stdout, "a directory ./- exists\n", "{r:?}");
}

#[test]
fn stdio_r45_gen_man_out_dash_is_a_directory() {
    let r = row("R45");
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(r.stdout, "a directory ./- exists\n", "{r:?}");
}

// ---- J8 replace notice, same file ----

#[test]
fn stdio_r50_replaced_line_spec_row() {
    assert_eq!(row("R50").stdout, "1\n");
}

#[test]
fn stdio_r51_replaced_line_encode() {
    let r = row("R51");
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.stdout.starts_with("mk1q"), "{r:?}");
    assert_eq!(r.stderr, format!("mk: replaced r.txt\n{NOTE}"), "{r:?}");
}

#[test]
fn stdio_r52_no_replaced_line_for_a_new_file() {
    assert_eq!(row("R52").stdout, "0\n");
}

#[test]
fn stdio_r53_replaced_path_single_quoted() {
    assert_eq!(row("R53").stdout, "mk: replaced 'a b.txt'\n");
}

#[test]
fn stdio_r54_replaced_leading_dash_gets_dot_slash() {
    assert_eq!(row("R54").stdout, "mk: replaced ./-r.txt\n");
}

#[test]
fn stdio_r55_replaced_unprintable_path_named_by_flag() {
    assert_eq!(row("R55").stdout, "mk: replaced the --out file\n");
}

#[test]
fn stdio_r56_replaced_symlink_named_as_given() {
    assert_eq!(
        row("R56").stdout,
        "mk: replaced l.txt\nl.txt is still a link\n"
    );
}

#[test]
fn stdio_r57_replaced_line_before_card_lines() {
    let r = row("R57");
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(
        r.stderr,
        format!("mk: replaced r.txt\ncard 1 of 2: lines 1-2\ncard 2 of 2: lines 3-4\n{NOTE}"),
        "{r:?}"
    );
}

#[test]
fn stdio_r58_replaced_line_with_json() {
    let r = row("R58");
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.stdout.starts_with("{\"card_count\":1"), "{r:?}");
    assert_eq!(r.stderr, format!("mk: replaced r.txt\n{NOTE}"), "{r:?}");
}

#[test]
fn stdio_r59_in_equals_out_still_refused() {
    let r = row("R59");
    assert_eq!(r.code, 8, "{r:?}");
    assert_eq!(
        r.stderr,
        "error: the --out file is the same file as the --keys file, so writing the card would replace the input mk is reading. Write to a new name.\n"
    );
}

#[test]
fn stdio_r60_stdin_is_never_the_same_file() {
    let r = row("R60");
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.stdout.starts_with("mk1q"), "{r:?}");
    assert_eq!(r.stderr, format!("mk: replaced k.txt\n{NOTE}"), "{r:?}");
}

#[test]
fn stdio_r61_no_replaced_line_on_a_failed_write() {
    let r = row("R61");
    assert_eq!(r.code, 32, "{r:?}");
    assert_eq!(
        r.stderr,
        "mk: cannot write the output: the --out file: Is a directory (os error 21)\n"
    );
}

#[test]
#[cfg(target_os = "linux")]
fn stdio_r62_no_replaced_line_for_a_stream_name() {
    let r = row("R62");
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(r.stdout, "", "{r:?}");
    assert_eq!(r.stderr, NOTE, "{r:?}");
}

#[test]
#[cfg(target_os = "linux")]
fn stdio_r63_stream_alias_of_stdin_still_refused() {
    let r = row("R63");
    assert_eq!(r.code, 8, "{r:?}");
    assert_eq!(
        r.stderr,
        "error: the --out file is the same file as standard input (--keys -), so writing the card would replace the input mk is reading. Write to a new name.\n"
    );
}

#[test]
#[cfg(target_os = "linux")]
fn stdio_r64_keys_dev_stdin_same_file_still_refused() {
    let r = row("R64");
    assert_eq!(r.code, 8, "{r:?}");
    assert_eq!(r.stdout, "1\n", "{r:?}");
    assert_eq!(
        r.stderr,
        "error: the --out file is the same file as the --keys file, so writing the card would replace the input mk is reading. Write to a new name.\n"
    );
}

#[test]
#[cfg(target_os = "linux")]
fn stdio_r65_replaced_line_for_a_regular_file_under_dev_shm() {
    assert_eq!(row("R65").stdout, "1\n");
}

#[test]
fn stdio_r66_stdout_same_as_stdin_still_refused() {
    let r = row("R66");
    assert_eq!(r.code, 8, "{r:?}");
    assert_eq!(r.stdout, "1\n", "{r:?}");
    assert!(
        r.stderr
            .starts_with("error: standard output is the same file as standard input (--keys -), so the card would go into the file mk reads its input from."),
        "{r:?}"
    );
}

#[test]
fn stdio_r67_md1_set_stdin_is_never_the_same_file() {
    let r = row("R67");
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(r.stdout, "mk1q\n", "{r:?}");
    assert_eq!(r.stderr, format!("mk: replaced m.txt\n{NOTE}"), "{r:?}");
}

// ---- J10 leading-dash remedy ----

fn tip_error(pos: usize, flag: &str, path: bool, usage: &str) -> String {
    format!(
        "error: unexpected argument at position {pos} (not echoed)\n\n  tip: a value that begins with '-' is read as a flag; write it as {flag}=VALUE{}\n\nUsage: {usage}\n\nFor more information, try '--help'.\n",
        if path { " or ./VALUE" } else { "" }
    )
}

#[test]
fn stdio_r70_leading_dash_tip_spec_row() {
    assert_eq!(row("R70").stdout, "1\n");
}

#[test]
fn stdio_r71_leading_dash_tip_full_text() {
    let r = row("R71");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(
        r.stderr,
        tip_error(3, "--in", true, "mk decode [OPTIONS] [MK1_STRINGS]...")
    );
}

#[test]
fn stdio_r72_leading_dash_remedies_run() {
    let r = row("R72");
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(r.stdout.matches("xpub:").count(), 2, "{r:?}");
}

#[test]
fn stdio_r73_leading_dash_tip_non_path_option() {
    let r = row("R73");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(
        r.stderr,
        tip_error(
            5,
            "--index",
            false,
            "mk derive [OPTIONS] <--path <PATH>|--index <INDEX>> [MK1_STRINGS]..."
        )
    );
}

#[test]
fn stdio_r74_no_tip_for_a_positional() {
    let r = row("R74");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(
        r.stderr,
        "error: unexpected argument at position 2 (not echoed)\n\nUsage: mk decode [OPTIONS] [MK1_STRINGS]...\n\nFor more information, try '--help'.\n"
    );
}

#[test]
fn stdio_r75_no_tip_after_an_equals_flag() {
    let r = row("R75");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(
        r.stderr,
        "error: unexpected argument at position 3 (not echoed)\n\nUsage: mk decode [OPTIONS] [MK1_STRINGS]...\n\nFor more information, try '--help'.\n"
    );
}

#[test]
fn stdio_r76_leading_dash_tip_encode_out() {
    let r = row("R76");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(r.stderr, tip_error(7, "--out", true, "mk encode [OPTIONS]"));
}

#[test]
fn stdio_r77_leading_dash_tip_vectors_out() {
    let r = row("R77");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(
        r.stderr,
        tip_error(3, "--out", true, "mk vectors [OPTIONS]")
    );
}

// ---- the harness pins themselves ----

/// The shared runner over one row, started the way a hostile shell would
/// start it: a relative BIN_DIR, a fish SHELL, a DISPLAY, and a BASH_ENV that
/// locks an exported function named `mk`. A decoy `mk` sits first on PATH, as
/// an installed one would.
#[cfg(target_os = "linux")]
fn run_rows(bash_env: bool) -> String {
    use std::os::unix::fs::PermissionsExt;
    let bin = std::path::PathBuf::from(env!("CARGO_BIN_EXE_mk"));
    let dir = bin.parent().unwrap();
    let d = tempfile::tempdir().unwrap();
    let decoy = d.path().join("decoy");
    std::fs::create_dir(&decoy).unwrap();
    std::fs::write(decoy.join("mk"), "#!/bin/sh\necho decoy\n").unwrap();
    std::fs::set_permissions(decoy.join("mk"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let rows = d.path().join("rows.tsv");
    std::fs::write(
        &rows,
        "P1\tmk --version; printf '%s|%s|%s\\n' \"$SHELL\" \"${DISPLAY-unset}\" \"${BASH_ENV-unset}\"\n",
    )
    .unwrap();
    let locked = d.path().join("bashenv");
    std::fs::write(
        &locked,
        "mk() { echo shadow; }\nexport -f mk\nreadonly -f mk\n",
    )
    .unwrap();
    let out = d.path().join("out.txt");
    let mut run = Command::new("bash");
    run.arg(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../design/FIX_stdio_contract.run-rows.sh"
    ))
    .arg(&rows)
    .arg(dir.file_name().unwrap())
    .arg(&out)
    .current_dir(dir.parent().unwrap())
    .env(
        "PATH",
        format!(
            "{}:{}",
            decoy.display(),
            std::env::var("PATH").unwrap_or_default()
        ),
    )
    .env("ROWTMP", d.path().join("rowtmp"))
    .env("SHELL", "/usr/bin/fish")
    .env("DISPLAY", ":9")
    .env_remove("BASH_ENV");
    if bash_env {
        run.env("BASH_ENV", &locked);
    }
    let o = run.output().unwrap();
    assert!(o.status.success(), "{o:?}");
    std::fs::read_to_string(&out).unwrap()
}

#[cfg(target_os = "linux")]
fn pinned_row_output() -> String {
    format!(
        "exit=0\n--- stdout\nmk {}\n/bin/bash|unset|unset\n",
        env!("CARGO_PKG_VERSION")
    )
}

#[test]
#[cfg(target_os = "linux")]
fn stdio_runner_relative_bindir() {
    let got = run_rows(false);
    assert!(got.contains(&pinned_row_output()), "{got}");
}

#[test]
#[cfg(target_os = "linux")]
fn stdio_runner_bash_env_preamble() {
    let got = run_rows(true);
    assert!(got.contains(&pinned_row_output()), "{got}");
}

/// The fixture's own pins, checked under the environment they guard against:
/// a fish SHELL, a BASH_ENV and an exported function set in the test's own
/// process (a child running only this test, so no other test sees them).
#[test]
fn stdio_pins_no_self_test() {
    const CHILD: &str = "STDIO_PINS_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let d = tempfile::tempdir().unwrap();
        let rc = d.path().join("bashenv");
        std::fs::write(&rc, "echo bash-env-ran\n").unwrap();
        let o = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "stdio_pins_no_self_test"])
            .env(CHILD, "1")
            .env("SHELL", "/usr/bin/fish")
            .env("BASH_ENV", &rc)
            .env("BASH_FUNC_mk%%", "() {  echo shadow\n}")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&o.stdout);
        assert!(o.status.success() && text.contains("1 passed"), "{o:?}");
        return;
    }
    let r = run_cmd("mk --version; printf '%s|%s\\n' \"$SHELL\" \"${BASH_ENV-unset}\"");
    let want = format!("mk {}\n/bin/bash|unset\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(
        (r.code, r.stdout.as_str(), r.stderr.as_str()),
        (0, want.as_str(), "")
    );
}
