//! Two cards in one run: each report line names one string.
use assert_cmd::Command;

#[test]
fn equal_chunk_indexes_are_told_apart() {
    let mk = || Command::cargo_bin("mk").unwrap();
    let mut input = Vec::new();
    for stub in ["deadbeef", "cafebabe"] {
        let o = mk()
            .args([
                "encode",
                "--xpub",
                "xpub6BmeGmRo4LosAcU21HDaGcvtaQ7GrqQcY48nBkE22qM6KVwQUjRJ1BGzk84SFVHgLcd61Vcnhr8petHexjjn5WbQ9PriVrRhphw4oCp2z6a",
                "--privacy-preserving",
                "--origin-path",
                "m/84'/0'/0'",
                "--policy-id-stub",
                stub,
            ])
            .output()
            .unwrap();
        let mut card: Vec<String> = String::from_utf8(o.stdout)
            .unwrap()
            .lines()
            .map(String::from)
            .collect();
        let c = if card[0].as_bytes()[20] == b'q' {
            "p"
        } else {
            "q"
        };
        card[0].replace_range(20..21, c);
        input.extend(card);
    }
    let out = mk().arg("repair").args(&input).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains("mk1 chunk 0 (string 1 of the input):"),
        "{text}"
    );
    assert!(
        text.contains("mk1 chunk 0 (string 3 of the input):"),
        "{text}"
    );
}
