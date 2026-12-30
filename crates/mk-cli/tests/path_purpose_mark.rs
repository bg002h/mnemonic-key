//! A path typed without quotes loses its `'` marks to the shell: `m/48'/1'/0'/2'`
//! reaches `mk` as `m/48/1/0/2`, a path no wallet uses, and `mk encode` made a
//! card at it. A known purpose without its mark, at the purpose or at a later
//! hardened step, is refused; `--path-exact` takes it. Reading such a card stays
//! allowed, with one line on stderr. Signet test keys.

use std::io::Write;
use std::process::{Command, Stdio};
use std::str::FromStr;

use bitcoin::NetworkKind;
use bitcoin::bip32::{ChildNumber, DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;

const TIE: &str = "11223344";

/// Exit code, stdout, stderr.
fn run_with(args: &[&str], stdin: &str) -> (i32, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mk"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    let o = child.wait_with_output().unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8(o.stderr).unwrap(),
    )
}

fn run(args: &[&str]) -> (i32, String, String) {
    run_with(args, "")
}

/// The master fingerprint and the key at `path` of a fixed signet seed.
fn key(path: &str) -> (String, String) {
    let secp = Secp256k1::new();
    let master = Xpriv::new_master(NetworkKind::Test, &[0x42; 32]).unwrap();
    let path = DerivationPath::from_str(path).unwrap();
    let child = master.derive_priv(&secp, &path).unwrap();
    (
        master.fingerprint(&secp).to_string(),
        Xpub::from_priv(&secp, &child).to_string(),
    )
}

fn encode_args(path: &str) -> Vec<String> {
    let (fp, xpub) = key(path);
    [
        "encode",
        "--xpub",
        &xpub,
        "--origin-fingerprint",
        &fp,
        "--origin-path",
        path,
        "--untied",
    ]
    .map(String::from)
    .to_vec()
}

fn encode(path: &str, exact: bool) -> (i32, String, String) {
    let mut args = encode_args(path);
    if exact {
        args.push("--path-exact".into());
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    run(&args)
}

/// The mk1 strings of a card at `path`, made with `--path-exact`.
fn card(path: &str) -> Vec<String> {
    let (code, out, err) = encode(path, true);
    assert_eq!(code, 0, "{path}: {err}");
    out.lines()
        .filter(|l| l.starts_with("mk1"))
        .map(String::from)
        .collect()
}

/// Refused (2) with nothing on stdout; with `--path-exact` the card is made and
/// one line says so. `guess` is the path with every mark put in by rule: it may
/// not be the wallet's, so the text does not hold it.
fn refused(typed: &str, read: &str, what: &str, guess: &str) {
    let (code, out, err) = encode(typed, false);
    assert_eq!((code, out.as_str()), (2, ""), "{typed}: {err}");
    let want = format!(
        "error: the path {read} {what}, so nothing was made. A shell takes a ' away when the \
         path is not in quotes. Look up the path of this key in the wallet's own software and \
         type it with h, which means the same as ' and needs no quotes. If the wallet shows \
         {read} as it stands, add --path-exact.\n"
    );
    assert_eq!(err, want, "{typed}");
    assert!(!err.contains(guess), "{typed}: {err}");
    let (code, out, err) = encode(typed, true);
    assert_eq!(code, 0, "{typed}: {err}");
    assert!(out.starts_with("mk1"), "{typed}: {out}");
    let want = format!(
        "warning: --path-exact: the path {read} {what}; the card is made at it as it stands.\n"
    );
    assert_eq!(err.matches(&want).count(), 1, "{typed}: {err}");
}

#[test]
fn encode_refuses_each_known_purpose_without_its_mark() {
    for (typed, meant) in [
        ("m/44/1/0", "m/44h/1h/0h"),
        ("m/45/0/0", "m/45h/0/0"),
        ("m/48/1/0/2", "m/48h/1h/0h/2h"),
        ("m/49/1/0", "m/49h/1h/0h"),
        ("m/84/1/0/0/0", "m/84h/1h/0h/0/0"),
        ("m/86/1/0", "m/86h/1h/0h"),
        ("m/87/1/0", "m/87h/1h/0h"),
        ("m/84", "m/84h"),
        ("m/352/1/0/0", "m/352h/1h/0h/0h"),
        ("m/270028/1/5/0", "m/270028h/1h/5h/0"),
    ] {
        let purpose = typed.split('/').nth(1).unwrap();
        let what = format!("begins with {purpose} without its hardening mark");
        refused(typed, typed, &what, meant);
    }
    // A mark that got through stays as it is.
    refused(
        "m/84/1'/0",
        "m/84/1h/0",
        "begins with 84 without its hardening mark",
        "m/84h/1h/0h",
    );
}

#[test]
fn encode_refuses_a_mark_lost_after_the_purpose() {
    for marked in ["'", "h"] {
        for (typed, read, step, meant) in [
            ("m/44M/1/0M", "m/44h/1/0h", "1 at step 2", "m/44h/1h/0h"),
            ("m/49M/1M/0", "m/49h/1h/0", "0 at step 3", "m/49h/1h/0h"),
            ("m/84M/1M/0", "m/84h/1h/0", "0 at step 3", "m/84h/1h/0h"),
            ("m/86M/1", "m/86h/1", "1 at step 2", "m/86h/1h"),
            ("m/87M/1/0", "m/87h/1/0", "1 at step 2", "m/87h/1h/0h"),
            (
                "m/48M/1M/0M/2",
                "m/48h/1h/0h/2",
                "2 at step 4",
                "m/48h/1h/0h/2h",
            ),
            (
                "m/84M/1M/0/0/0",
                "m/84h/1h/0/0/0",
                "0 at step 3",
                "m/84h/1h/0h/0/0",
            ),
            (
                "m/352M/1M/0M/1",
                "m/352h/1h/0h/1",
                "1 at step 4",
                "m/352h/1h/0h/1h",
            ),
            (
                "m/270028M/1M/5",
                "m/270028h/1h/5",
                "5 at step 3",
                "m/270028h/1h/5h",
            ),
        ] {
            let what = format!("has {step} without its hardening mark");
            refused(&typed.replace('M', marked), read, &what, meant);
        }
    }
}

#[test]
fn encode_takes_right_and_custom_paths_as_before() {
    for path in [
        "m/44'/1'/0'",
        "m/44h/1h/0h/0/5",
        "m/45'",
        "m/45h/0/0",
        "m/48'/1'/0'/2'",
        "m/48h/1h/0h/2h/0/1",
        "m/48h/1h/0h",
        "m/49'/1'/0'",
        "m/84'/1'/0'",
        "m/84h/1h/0h",
        "m/84h/1h",
        "m/86h/1h/0h",
        "m/87h/1h/0h",
        "m/0/0",
        "m/1/84/0",
        "m/352h/1h/0h",
        "m/352h/1h/0h/1h/0",
        "m/270028h/1h/5h",
        "m/270028h/1h/5h/0/3",
        "m/270029/1/0",
        "m/9999h/1/0",
    ] {
        for exact in [false, true] {
            let (code, out, err) = encode(path, exact);
            assert_eq!(code, 0, "{path}: {err}");
            assert!(out.starts_with("mk1"), "{path}: {out}");
            assert!(!err.contains("hardening mark"), "{path}: {err}");
        }
    }
}

/// The lost mark is named, not the key's depth or child number, which rule the
/// path out too.
#[test]
fn encode_names_the_lost_mark_before_the_key() {
    let (fp, xpub) = key("m/48h/1h/0h/2h");
    let args = [
        "encode",
        "--xpub",
        &xpub,
        "--origin-fingerprint",
        &fp,
        "--origin-path",
        "m/48/1/0/2",
        "--tie",
        TIE,
    ];
    let (code, out, err) = run(&args);
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert!(
        err.contains("begins with 48 without its hardening mark"),
        "{err}"
    );
}

/// `--keys` and `--in`, from a file and from stdin.
#[test]
fn encode_refuses_a_key_record_without_its_marks() {
    let (fp, good) = key("m/84h/1h/0h");
    let (_, bad) = key("m/48/1/0/2");
    let records = format!("# keys\n[{fp}/84'/1'/0']{good}\n[{fp}/48/1/0/2]{bad}\n");
    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("path-mark-keys.txt");
    std::fs::write(&file, &records).unwrap();
    let file = file.to_str().unwrap();
    for (flag, source, stdin) in [
        ("--keys", file, ""),
        ("--in", file, ""),
        ("--keys", "-", records.as_str()),
        ("--in", "-", records.as_str()),
    ] {
        let mut args = vec!["encode", flag, source, "--tie", TIE];
        let (code, out, err) = run_with(&args, stdin);
        assert_eq!((code, out.as_str()), (2, ""), "{flag} {source}: {err}");
        let shown = if source == "-" { "<stdin>" } else { "file" };
        let want = format!(
            "error: {flag} {shown}:3: the path m/48/1/0/2 begins with 48 without its \
             hardening mark, so nothing was made."
        );
        assert!(err.contains(&want), "{flag} {source}: {err}");
        args.push("--path-exact");
        let (code, out, err) = run_with(&args, stdin);
        assert_eq!(code, 0, "{flag} {source}: {err}");
        assert!(out.starts_with("mk1"), "{out}");
        let want = "warning: --path-exact: key 2 of 2: the path m/48/1/0/2 begins with 48 without \
                    its hardening mark; the card is made at it as it stands.\n";
        assert_eq!(err.matches(want).count(), 1, "{flag} {source}: {err}");
        assert!(!err.contains("key 1 of 2:"), "{err}");
    }
}

/// Every verb that reads a card says one line and keeps its exit code.
#[test]
fn reading_a_card_at_such_a_path_says_one_line() {
    for (path, what) in [
        ("m/48/1/0/2", "48 at step 1"),
        ("m/84h/1h/0", "0 at step 3"),
        ("m/270028/1/5/0", "270028 at step 1"),
    ] {
        let strings = card(path);
        let note = format!(
            "note: the mk1 card's path {path} has an unusual form: {what} has no hardening \
             mark. Check it against the path the wallet shows.\n"
        );
        for verb in [
            vec!["decode"],
            vec!["decode", "--json"],
            vec!["inspect"],
            vec!["verify"],
            vec!["verify", "--origin-path", path],
            vec!["address", "--address-type", "p2wpkh"],
            vec!["derive", "--index", "0"],
            vec!["repair"],
        ] {
            let mut args = verb.clone();
            args.extend(strings.iter().map(String::as_str));
            let (code, _, err) = run(&args);
            assert_eq!(code, 0, "{verb:?} {path}: {err}");
            assert_eq!(err.matches(&note).count(), 1, "{verb:?} {path}: {err}");
        }
    }
    let strings = card("m/84h/1h/0h");
    for verb in ["decode", "inspect", "verify", "repair"] {
        let mut args = vec![verb];
        args.extend(strings.iter().map(String::as_str));
        let (code, _, err) = run(&args);
        assert_eq!(code, 0, "{verb}: {err}");
        assert!(!err.contains("unusual form"), "{verb}: {err}");
    }
}

/// The published vectors: each one that is a card is still made, to the same
/// strings, without `--path-exact`.
#[test]
fn published_vectors_are_made_as_before() {
    let corpus: serde_json::Value =
        serde_json::from_str(mk_codec::test_vectors::V0_1_JSON).unwrap();
    let mut made = 0;
    for v in corpus["vectors"].as_array().unwrap() {
        let input = &v["input"];
        if v["expected"].is_null() || input["origin_path"].is_null() {
            continue;
        }
        // `mk encode` cannot make a card in the short form yet.
        if input["short_path"].as_bool() == Some(true) {
            continue;
        }
        let name = v["name"].as_str().unwrap();
        let csid = input["chunk_set_id"].as_u64().map(|n| format!("0x{n:05x}"));
        let mut args = vec!["encode", "--xpub", input["xpub"].as_str().unwrap()];
        args.extend(["--origin-path", input["origin_path"].as_str().unwrap()]);
        match input["origin_fingerprint"].as_str() {
            Some(fp) => args.extend(["--origin-fingerprint", fp]),
            None => args.push("--privacy-preserving"),
        }
        let ties = input["wallet_ties"].as_array().unwrap();
        for tie in ties {
            args.extend(["--tie", tie.as_str().unwrap()]);
        }
        if ties.is_empty() {
            args.push("--untied");
        }
        if let Some(id) = &csid {
            args.extend(["--chunk-set-id", id]);
        }
        let (code, out, err) = run(&args);
        assert_eq!(code, 0, "{name}: {err}");
        assert!(!err.contains("hardening mark"), "{name}: {err}");
        let want: Vec<&str> = v["expected"]["strings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().unwrap())
            .collect();
        assert_eq!(out.lines().collect::<Vec<_>>(), want, "{name}");
        made += 1;
    }
    assert!(made >= 18, "only {made} vectors were made");
}

/// `wsh(multi(2,@0,@1))` with keys, both at `m/48'/0'/0'/2'`.
const POLICY: [&str; 4] = [
    "md1phfqjscqypfdsssj5qqcyxppgtcgu79mg9d2h0xd69wpyhwsv0jskp2rsal4egz4ep5859tgszz6nfrmxxu",
    "md1phfqjscyyl6smtcxjz9m806prlsm794tkxqs6806lhaeh6reknylagmwyjycf8044xtt9f2sh8s2qmluz9k",
    "md1phfqjsct7ph7e30f8tpwunu5uevrz28llsnr4qya3jx00arhdt3p75feg52qpln6pv7sunxm82xcuvzwz77",
    "md1phfqjscwuq7cmsyjgffgkpqmffa5k8pmzr2lxjzma0qfygnue7d40v4943v82ujlhrqtpecdsed8lzy4",
];

/// `POLICY` with the test key at `key_path` as its `@0`, and `path` for both keys.
fn policy_at(key_path: &str, path: &str) -> String {
    let mut d = md_codec::reassemble(&POLICY).unwrap();
    let key: Xpub = key(key_path).1.parse().unwrap();
    let mut wire = [0u8; 65];
    wire[..32].copy_from_slice(key.chain_code.as_bytes());
    wire[32..].copy_from_slice(&key.public_key.serialize());
    d.tlv.pubkeys.as_mut().unwrap()[0].1 = wire;
    d.tlv.fingerprints = None;
    let md_codec::origin_path::PathDeclPaths::Shared(shared) = &mut d.path_decl.paths else {
        panic!("one path for both keys");
    };
    let steps = DerivationPath::from_str(path).unwrap();
    for (c, step) in shared.components.iter_mut().zip(&steps) {
        c.hardened = step.is_hardened();
        c.value = match *step {
            ChildNumber::Normal { index } | ChildNumber::Hardened { index } => index,
        };
    }
    md_codec::split(&d).unwrap().join("\n") + "\n"
}

/// The rule holds whatever says which wallet the card names, and
/// `--path-exact` does not lift the comparison with the policy card.
#[test]
fn the_rule_holds_with_every_way_to_name_the_wallet() {
    let (lost, kept) = ("m/48/1/0/2", "m/48h/1h/0h/2h");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let file = |name: &str, body: String| {
        let p = dir.join(name);
        std::fs::write(&p, body).unwrap();
        p.to_str().unwrap().to_string()
    };
    let same = file("path-mark-same.md1", policy_at(lost, lost));
    let other = file("path-mark-other.md1", policy_at(lost, kept));
    let make = |source: &[&str], exact: &[&str]| {
        let mut args = encode_args(lost);
        args.truncate(args.len() - 1);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        run(&[&args, source, exact].concat())
    };
    for source in [
        &["--untied"][..],
        &["--tie", TIE],
        &["--from-md1-set", &same],
        &["--from-md1-set", &other],
    ] {
        let (code, out, err) = make(source, &[]);
        assert_eq!((code, out.as_str()), (2, ""), "{source:?}: {err}");
        assert!(err.contains("without its hardening mark"), "{err}");

        let (code, out, err) = make(source, &["--path-exact"]);
        if source[1..] == [&other] {
            assert_eq!((code, out.as_str()), (1, ""), "{source:?}: {err}");
            assert!(err.contains("contradicts its own policy"), "{err}");
        } else {
            assert_eq!(code, 0, "{source:?}: {err}");
            assert!(out.starts_with("mk1"), "{out}");
            assert!(err.contains("the card is made at it as it stands"), "{err}");
        }
    }
}
