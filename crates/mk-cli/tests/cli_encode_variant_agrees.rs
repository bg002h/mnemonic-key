//! `mk encode --json` and `mk decode --json` name one card's code alike.
use assert_cmd::Command;

fn variant(args: &[&str]) -> (String, Vec<String>) {
    let o = Command::cargo_bin("mk")
        .unwrap()
        .args(args)
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    let strings = v["mk1_strings"]
        .as_array()
        .map(|a| a.iter().map(|s| s.as_str().unwrap().to_string()).collect())
        .unwrap_or_default();
    (v["code_variant"].as_str().unwrap().to_string(), strings)
}

#[test]
fn encode_and_decode_json_agree_on_code_variant() {
    let (made, strings) = variant(&[
        "encode",
        "--xpub",
        "xpub6BmeGmRo4LosAcU21HDaGcvtaQ7GrqQcY48nBkE22qM6KVwQUjRJ1BGzk84SFVHgLcd61Vcnhr8petHexjjn5WbQ9PriVrRhphw4oCp2z6a",
        "--origin-fingerprint",
        "73c5da0a",
        "--origin-path",
        "m/84'/0'/0'",
        "--policy-id-stub",
        "deadbeef",
        "--json",
    ]);
    let mut args = vec!["decode", "--json"];
    args.extend(strings.iter().map(String::as_str));
    assert_eq!(made, "mixed");
    assert_eq!(variant(&args).0, made);
}
