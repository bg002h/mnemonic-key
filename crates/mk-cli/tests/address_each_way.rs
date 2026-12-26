//! What the other suites did not hold: `--chain change` by itself, `--range`,
//! the test-network forms of the base58 addresses, the prefix check of a key
//! record, and the hardened word of `mk inspect`. Each of these could be wrong
//! with every other test green (planted, pre-release review 2026-12-25).
//! The addresses are those of BIP 84 and BIP 49; the `p2pkh` one is `md`'s.

use assert_cmd::Command;

/// BIP 84, account 0.
const BIP84: &str = "zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs";
const BIP84_RECEIVE_1: &str = "bc1qnjg0jd8228aq7egyzacy8cys3knf9xvrerkf9g";
const BIP84_CHANGE_0: &str = "bc1q8c6fshw2dlwun7ekn9qwf37cu2rn755upcp6el";
/// BIP 49, account 0 on testnet.
const BIP49: &str = "upub5EFU65HtV5TeiSHmZZm7FUffBGy8UKeqp7vw43jYbvZPpoVsgU93oac7Wk3u6moKegAEWtGNF8DehrnHtv21XXEMYRUocHqguyjknFHYfgY";
const BIP49_RECEIVE_0: &str = "2Mww8dCYPUpKHofjgcXcBCEGmniw9CoaiD2";
/// `m/44'/1'/0'` of the same words.
const KEY44: &str = "tpubDC5FSnBiZDMmhiuCmWAYsLwgLYrrT9rAqvTySfuCCrgsWz8wxMXUS9Tb9iVMvcRbvFcAHGkMD5Kx8koh4GquNGNTfohfk7pgjhaPCdXpoba";
const KEY44_RECEIVE_0: &str = "mkpZhYtJu2r87Js3pDiWJDmPte2NRZ8bJV";

/// Exit code, stdout, stderr.
fn mk(args: &[&str]) -> (i32, String, String) {
    let o = Command::cargo_bin("mk")
        .unwrap()
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8(o.stderr).unwrap(),
    )
}

/// `mk VERB CARD ARGS`, exit 0, for an untied card of `key` at `path`.
fn read(verb: &str, key: &str, path: &str, args: &[&str]) -> String {
    let (code, card, err) = mk(&[
        "encode",
        "--xpub",
        key,
        "--origin-path",
        path,
        "--privacy-preserving",
        "--untied",
    ]);
    assert_eq!(code, 0, "{err}");
    let mut all = vec![verb];
    all.extend(card.lines());
    all.extend(args);
    let (code, out, err) = mk(&all);
    assert_eq!(code, 0, "{err}");
    out
}

#[test]
fn change_by_itself_and_a_range_give_the_published_addresses() {
    let of = |args: &[&str]| read("address", BIP84, "m/84'/0'/0'", args);
    assert_eq!(
        of(&["--chain", "change", "--count", "1"]),
        format!("  0  {BIP84_CHANGE_0}\n")
    );
    assert_eq!(of(&["--range", "1,1"]), format!("  1  {BIP84_RECEIVE_1}\n"));
}

#[test]
fn a_test_network_card_gives_test_network_addresses() {
    for (key, path, kind, first) in [
        (BIP49, "m/49'/1'/0'", "p2sh-p2wpkh", BIP49_RECEIVE_0),
        (KEY44, "m/44'/1'/0'", "p2pkh", KEY44_RECEIVE_0),
    ] {
        for net in ["testnet", "signet", "regtest"] {
            let args = ["--network", net, "--count", "1", "--json"];
            let v: serde_json::Value =
                serde_json::from_str(&read("address", key, path, &args)).unwrap();
            assert_eq!(v["addresses"][0]["address"], first, "{kind} {net}");
            assert_eq!(v["address_type"], kind);
            assert_eq!(v["network"], net);
        }
    }
}

#[test]
fn a_key_record_whose_prefix_and_path_disagree_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("keys");
    std::fs::write(&file, format!("[73c5da0a/49'/0'/0']{BIP84}\n")).unwrap();
    let (code, out, err) = mk(&["encode", "--untied", "--keys", file.to_str().unwrap()]);
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert!(err.contains("SLIP-0132/origin-path mismatch"), "{err}");
}

#[test]
fn inspect_says_which_steps_are_hardened() {
    let out = read("inspect", BIP84, "m/84'/0'/0'", &[]);
    assert!(out.contains("component[0]:       84h (hardened)"), "{out}");
}
