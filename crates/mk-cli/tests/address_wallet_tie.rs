//! `mk address` and the wallet that the card names. The addresses it prints are
//! those of the wallet of this key alone; a card that names other wallets is
//! refused. The policy cards were made with `md` 0.28.0-dev and the addresses
//! are its own. Published signet test keys only.

use assert_cmd::Command;

/// `m/84'/1'/0'` of `abandon ... about`.
const KEY: &str = "tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";

/// `wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))` with both keys at `m/84'/1'/0'`.
const TWO_OF_TWO: &[&str] = &[
    "md1pma7fscqyp802guyqqcy8ppgtcgu79mg9dcdzxlz9wpy8jxzqdlwfstzrksdxjxm2ytrwz689gsreudgxml",
    "md1pma7fsc95c3dp55r3h0xmpqec50kxqwxyqac3c8mu0myvvm7myaups8nhpplea7jtz09ajta5azeswd54gd",
    "md1pma7fscgs365ueqzqfagjz6f8lq205rc35qkd495j5c98p93w6vvwdjm78tt0dfnq0c57kjhweearaf8gpk",
    "md1pma7fscwp0zgqxnvy9m07cqhzzlsftj3upcx5rd787e5at9kmm4jjzh3ucr2dxkqxqnlntfesh0mc0l",
];
/// `wpkh(@0/<0;1>/*)`, the wallet whose addresses `mk address` prints.
const ALONE: &[&str] = &[
    "md1pud2ksgqyq802guyqqcq92pq7gcgphaexpvgw6p56gmdg3vdcf5c3dp55r3h0xmpqec5g8jav59yw0j75d",
    "md1pud2ksg8mrq8rzqwugura78ajxxdldjw7qcremsslu7lf938j7ezz82nnyqgp84zgtgadc45le7u6uxr",
];
/// `wpkh(@0/*)`: the same key, no receive and change chain.
const FLAT: &[&str] = &[
    "md1p3ywlsgqyq802guqqz4qs0yvyqm7unqky8dq6dydk5gkxuy6vgks62pcmhndssvu286wpupmz9d4xaa7",
    "md1p3ywlsgxxqwxyqac3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysksql3lu0an74gk2v",
];
/// The first address of `ALONE`.
const FIRST: &str = "  0  tb1q6rz28mcfaxtmd6v789l9rrlrusdprr9pqcpvkl\n";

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

/// The card of `KEY` that names the wallets of these policy cards.
fn card(policies: &[&[&str]]) -> Vec<String> {
    let mut args = vec!["encode", "--xpub", KEY, "--origin-fingerprint", "73c5da0a"];
    args.extend(["--origin-path", "m/84'/1'/0'"]);
    for s in policies.concat() {
        args.extend(["--from-md1", s]);
    }
    let (code, out, err) = mk(&args);
    assert_eq!(code, 0, "{err}");
    out.lines().map(str::to_string).collect()
}

/// `mk address` for the first signet address of the card.
fn address(card: &[String], extra: &[&str]) -> (i32, String, String) {
    let mut args = vec!["address", "--network", "signet", "--count", "1"];
    args.extend(card.iter().map(String::as_str));
    args.extend(extra);
    mk(&args)
}

#[test]
fn a_card_of_another_wallet_gives_no_address() {
    for policy in [TWO_OF_TWO, FLAT] {
        let card = card(&[policy]);
        for extra in [&[][..], &["--json"], &["--address-type", "p2wpkh"]] {
            let (code, out, err) = address(&card, extra);
            assert_eq!(code, 2, "{extra:?}: {out}{err}");
            assert!(!format!("{out}{err}").contains("tb1q"), "{extra:?}: {out}");
        }
    }
    let (_, _, err) = address(&card(&[TWO_OF_TWO]), &[]);
    assert!(err.contains("the card names wallet 229b2ce5"), "{err}");
    assert!(
        err.contains("`md address <MD1>... --from-mk1-file FILE`"),
        "{err}"
    );
}

#[test]
fn a_card_of_the_wallet_of_this_key_alone_gives_its_addresses() {
    for policies in [&[ALONE][..], &[TWO_OF_TWO, ALONE]] {
        let (code, out, err) = address(&card(policies), &[]);
        assert_eq!((code, out.as_str()), (0, FIRST), "{err}");
    }
}

/// The wallet of this key alone, for each kind of address: the ties are the
/// ones that `mk encode --from-md1` puts on the card for the policy card of `md`.
#[test]
fn every_kind_of_address_knows_its_own_wallet() {
    for (kind, tie, first) in [
        ("p2pkh", PKH.0, PKH.1),
        ("p2sh-p2wpkh", SH_WPKH.0, SH_WPKH.1),
        ("p2wpkh", WPKH.0, WPKH.1),
        ("p2tr", TR.0, TR.1),
    ] {
        let mut args = vec!["encode", "--xpub", KEY, "--origin-fingerprint", "73c5da0a"];
        args.extend(["--origin-path", "m/84'/1'/0'", "--tie", tie]);
        let (code, out, err) = mk(&args);
        assert_eq!(code, 0, "{err}");
        let card: Vec<String> = out.lines().map(str::to_string).collect();
        let (code, out, err) = address(&card, &["--address-type", kind]);
        assert_eq!((code, out), (0, format!("  0  {first}\n")), "{kind}: {err}");
        let other = if kind == "p2tr" { "p2pkh" } else { "p2tr" };
        assert_eq!(
            address(&card, &["--address-type", other]).0,
            2,
            "{kind} card as {other}"
        );
    }
}

/// Tie and first signet address of `pkh`, `sh(wpkh)`, `wpkh` and `tr` of `KEY`.
const PKH: (&str, &str) = ("f5398852", "mzYpQmSAGYWWyTLiLGbGaG8T3rHdjNcV11");
const SH_WPKH: (&str, &str) = ("072d124e", "2NB84vJ7RpPfRKaQbByMUK4d49nge4GFyfM");
const WPKH: (&str, &str) = ("cdd1a3e4", "tb1q6rz28mcfaxtmd6v789l9rrlrusdprr9pqcpvkl");
const TR: (&str, &str) = (
    "58091856",
    "tb1phnp43fdhgw0j796dfgh2lx80sk6xvdmge0tfflzm69wgf99a22aqkwkh9f",
);
