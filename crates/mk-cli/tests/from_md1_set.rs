//! `mk encode --from-md1-set FILE` (P3, SPEC §10).
//!
//! §10's acceptance pipeline is `md encode --out wallet.md1` and then
//! `mk encode --from-md1-set wallet.md1`, so this flag reads what `md` wrote.
//!
//! **The load-bearing property is EQUIVALENCE**, exactly as `--keys` is to a
//! per-key loop: `--from-md1-set FILE` must bind the tie the way the repeated
//! `--from-md1` it replaces does, byte for byte. A flag that merely "worked"
//! could bind a different tie and mint a card that engraves fine and is refused
//! at recovery.
//!
//! **And it must be independent of which era wrote the file.** Today `md encode`
//! prints a `chunk-set-id:` header on stdout and groups its output space-5;
//! after the `md` branch lands it does neither. This flag skips every line that
//! is not an md1 string and strips display separators, so both eras' files work
//! — which is what lets it be built and gated before `md` changes at all.

use std::process::Command;

use assert_cmd::cargo::CommandCargoExt;

/// A REAL keyed wallet-policy md1, five chunks, minted by the primary
/// `md encode --force-chunked` — the same fixture `from_md1_chunk_sets.rs` uses.
/// A keyed policy is 259 data symbols against a regular-code cap of 80, so it
/// cannot arrive any other way.
const KEYED_POLICY_A: [&str; 5] = [
    "md1ps5ss3qqypfdsssj5qqcyxppgtcgu79mg9d2h0xd6dw9yqqqqqq9m5rru59sg8ujjpvj8vjsdd",
    "md1ps5ss3q9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs6806lhaes9lww0utxdwn8q",
    "md1ps5ss3qtapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jnqqqqqqyevrqndn6jp35lg09y",
    "md1ps5ss3qd9rllcf36szwcer8h73mk4csl2yu529qqleaqk0gwfmsrmrwqjfp9q79j4slhxp3rhg",
    "md1ps5ss3qj3vzpkjnmfvwrkyx47dy9h67qjg38enum27e2ttzcw4e9lwxqfytcxvah29jql",
];

/// A second, distinct keyed policy: the same two keys at threshold 1. Ten
/// strings across the two files are TWO cards, not ten.
const KEYED_POLICY_B: [&str; 5] = [
    "md1pafzh3qqypfdsssj5qqcyxqpgtcgu79mg9d2h0xd6dw9yqqqqqq9m5rru59sgr3ynyl7pxypld",
    "md1pafzh3q9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs6806lhaesjcxnnn7fxrv5n",
    "md1pafzh3qtapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jnqqqqqqyevrqy2m8wwym59skh",
    "md1pafzh3qd9rllcf36szwcer8h73mk4csl2yu529qqleaqk0gwfmsrmrwqjfp9qfz6gvszf2uuym",
    "md1pafzh3qj3vzpkjnmfvwrkyx47dy9h67qjg38enum27e2ttzcw4e9lwxqfvt9vnhf854aw",
];

/// `@0` of both policies. `mk encode` refuses to stamp a card with a KEYED
/// policy's tie unless the xpub is one of that policy's cosigners, so the
/// fixture has to be a real member.
const V1_XPUB: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";
const V1_FP: &str = "73c5da0a";
const V1_PATH: &str = "m/48'/0'/0'/2'";

fn mk() -> Command {
    Command::cargo_bin("mk").expect("mk binary")
}

fn base() -> Vec<String> {
    [
        "encode",
        "--xpub",
        V1_XPUB,
        "--origin-fingerprint",
        V1_FP,
        "--origin-path",
        V1_PATH,
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

fn run(extra: &[String]) -> std::process::Output {
    mk().args(base()).args(extra).output().unwrap()
}

fn stdout_of(out: &std::process::Output) -> String {
    assert!(
        out.status.success(),
        "mk encode failed ({:?}): {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout.clone()).unwrap()
}

fn repeated(chunks: &[&str]) -> Vec<String> {
    let mut v = Vec::new();
    for c in chunks {
        v.push("--from-md1".to_string());
        v.push((*c).to_string());
    }
    v
}

fn write(dir: &std::path::Path, name: &str, body: &str) -> std::path::PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, body).unwrap();
    p
}

fn set_args(paths: &[&std::path::Path]) -> Vec<String> {
    let mut v = Vec::new();
    for p in paths {
        v.push("--from-md1-set".to_string());
        v.push(p.to_str().unwrap().to_string());
    }
    v
}

/// THE test: the flag is byte-equal to the repeated flag it replaces.
#[test]
fn from_md1_set_equals_four_repeated_from_md1() {
    let d = tempfile::tempdir().unwrap();
    let f = write(
        d.path(),
        "wallet.md1",
        &format!("{}\n", KEYED_POLICY_A.join("\n")),
    );

    let via_repeat = stdout_of(&run(&repeated(&KEYED_POLICY_A)));
    let via_set = stdout_of(&run(&set_args(&[&f])));

    assert_eq!(
        via_set, via_repeat,
        "--from-md1-set must name the same wallet"
    );
    assert!(via_set.starts_with("mk1"));
}

/// **The header-tolerance assertion is what makes this entry independent of the
/// `md` branch**, and it is testable now: today's `md encode --force-chunked`
/// prints `chunk-set-id: 0x…` on stdout ahead of the artifact, and after the
/// `md` branch lands it will not. Both files must work.
#[test]
fn from_md1_set_skips_a_chunk_set_id_header() {
    let d = tempfile::tempdir().unwrap();
    let clean = write(
        d.path(),
        "clean.md1",
        &format!("{}\n", KEYED_POLICY_A.join("\n")),
    );
    let with_header = write(
        d.path(),
        "headered.md1",
        &format!("chunk-set-id: 0x6386e\n{}\n", KEYED_POLICY_A.join("\n")),
    );

    assert_eq!(
        stdout_of(&run(&set_args(&[&with_header]))),
        stdout_of(&run(&set_args(&[&clean]))),
        "a non-md1 line must be skipped, not bound"
    );
}

/// Blank lines, `#` comments and stray prose are skipped too — a file a human
/// annotated is still a wallet file.
#[test]
fn from_md1_set_skips_blanks_comments_and_prose() {
    let d = tempfile::tempdir().unwrap();
    let clean = write(
        d.path(),
        "clean.md1",
        &format!("{}\n", KEYED_POLICY_A.join("\n")),
    );
    let messy = write(
        d.path(),
        "messy.md1",
        &format!(
            "# our reasonably complex wallet\n\nchunk-set-id: 0x6386e\n{}\n\nnote: keep this safe\n",
            KEYED_POLICY_A.join("\n")
        ),
    );
    assert_eq!(
        stdout_of(&run(&set_args(&[&messy]))),
        stdout_of(&run(&set_args(&[&clean])))
    );
}

/// A GROUPED file and an UNGROUPED one bind identically, so the flag never has
/// to know which era wrote it.
#[test]
fn from_md1_set_accepts_grouped_and_ungrouped_alike() {
    let d = tempfile::tempdir().unwrap();
    let ungrouped = write(
        d.path(),
        "ungrouped.md1",
        &format!("{}\n", KEYED_POLICY_A.join("\n")),
    );
    let mut body = String::new();
    for c in KEYED_POLICY_A {
        for (i, ch) in c.chars().enumerate() {
            if i > 0 && i % 5 == 0 {
                body.push(' ');
            }
            body.push(ch);
        }
        body.push('\n');
    }
    assert!(body.contains(' '), "precondition: grouped");
    let grouped = write(d.path(), "grouped.md1", &body);

    assert_eq!(
        stdout_of(&run(&set_args(&[&grouped]))),
        stdout_of(&run(&set_args(&[&ungrouped])))
    );
}

/// Repeatable, and it composes with `--from-md1`: two policies are TWO ties on
/// one card, and the card is the same in whatever order and by whatever flag
/// they were given (ties stand on the card in rising order).
#[test]
fn from_md1_set_is_repeatable_and_composes() {
    let d = tempfile::tempdir().unwrap();
    let file = |name: &str, md1: &[&str]| write(d.path(), name, &format!("{}\n", md1.join("\n")));
    let a = file("a.md1", &KEYED_POLICY_A);
    let b = file("b.md1", &KEYED_POLICY_B);

    let mut repeat = repeated(&KEYED_POLICY_A);
    repeat.extend(repeated(&KEYED_POLICY_B));
    let mut reversed = repeated(&KEYED_POLICY_B);
    reversed.extend(repeated(&KEYED_POLICY_A));
    let mut mixed = set_args(&[&a]);
    mixed.extend(repeated(&KEYED_POLICY_B));

    let want = stdout_of(&run(&set_args(&[&a, &b])));
    for args in [set_args(&[&b, &a]), repeat, reversed, mixed] {
        assert_eq!(stdout_of(&run(&args)), want, "{args:?}");
    }
    assert_ne!(stdout_of(&run(&set_args(&[&a]))), want);
}

/// **A file with no md1 in it is REFUSED, not silently skipped to nothing.**
///
/// "Skip every line that is not an md1 string" is what makes the flag tolerant
/// of a header — and, unguarded, it is also what would make a mistyped path to a
/// README name no wallet. `mk encode` would then fall through to
/// "say which wallet the card names" and list a flag the operator did supply,
/// or worse, mint against some other wallet they did.
#[test]
fn from_md1_set_with_no_md1_lines_is_refused_naming_the_file() {
    let d = tempfile::tempdir().unwrap();
    let empty = write(d.path(), "readme.txt", "# no cards here\n\njust prose\n");
    let out = run(&set_args(&[&empty]));
    assert_eq!(
        out.status.code(),
        Some(2),
        "a file with no md1 strings is an invalid input (2)"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    // MKE-W2: the file is named by its flag, never by its path.
    assert!(
        stderr.contains("--from-md1-set file: no md1 strings found") && !stderr.contains("readme"),
        "the refusal must name the --from-md1-set file, not its path; got {stderr:?}"
    );
    assert!(
        stderr.contains("--from-md1-set"),
        "and the flag; got {stderr:?}"
    );
}

/// An unreadable path is reported against `--from-md1-set`.
#[test]
fn from_md1_set_bad_path_names_the_flag() {
    let out = run(&[
        "--from-md1-set".to_string(),
        "/nonexistent/wallet.md1".to_string(),
    ]);
    assert_ne!(out.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !stderr.contains("unexpected argument"),
        "--from-md1-set must be a real flag, not a clap parse error; got {stderr:?}"
    );
    assert!(stderr.contains("--from-md1-set"), "got {stderr:?}");
}

/// A COMPLETE keyed policy (two keys, `n == 2`) must refuse an xpub that is not
/// one of its cosigners: exit 1 (NO) naming "is not a cosigner". (BIP-32 test
/// vector 1 master key, a real xpub that is not in the fixture.)
#[test]
fn encode_from_complete_keyed_md1_refuses_non_member_xpub() {
    const OTHER_XPUB: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";
    let out = mk()
        .args([
            "encode",
            "--xpub",
            OTHER_XPUB,
            "--origin-fingerprint",
            "3442193e",
            "--origin-path",
            "m",
        ])
        .args(repeated(&KEYED_POLICY_A))
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "got {stderr:?}");
    assert!(stderr.contains("is not a cosigner"), "got {stderr:?}");
}
