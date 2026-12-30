//! `mk encode --from-md1` and md1 cards that hold the parent fingerprint of each
//! key (md1 field 0x06, SPEC_md1_keyed_self_sufficient_v0_1.md).

use std::process::{Command, Output};

use assert_cmd::cargo::CommandCargoExt;

/// A 2-of-3 with its keys, as `md encode` makes it.
const CARD: [&str; 6] = [
    "md1pukqd3gqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcclkxknrxhn796c9yrj820h67ajelp5avc57670n4ugw",
    "md1pukqd3g9ac5czvh6w8u7ecttn5axqwqgs9mesak5g8twusuqdtgag0nvpgezmk3k6gv88sj5s064dwvzv0r3p",
    "md1pukqd3gfrnsvqajsz7npnjl9q0jjx992d365k0kzhdknu9qjj4flxl5puadal5n2whp75s5vh6u6jpu5cdppt",
    "md1pukqd3gdyl2y4a667n6mt70rfefgf2qu3dnlz3ernec66754la7d7dd8sg9jyglu2mx3hg2yyz6enhrrk7wqn",
    "md1pukqd3gsruvktrj0d6je28wt2qf495r0n6q7qw99uv9n5zjhnweg7yju4d3k6k2t2ft0pyusnzy6cztvz43cv",
    "md1pukqd3g55jy9gp8tam8lfvjkktcc6t38nsw9s4rs4qwunumhpjm40ndg4pflhc4ycqq6j0xxsn7fm58m",
];

/// The same wallet in the form with field 0x02, which held no parent fingerprint.
const OLD: [&str; 6] = [
    "md1pehqupgqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcclkxknrzhs7qaf7ltmkt8uxhhzsmqmjh8fm3a9v4",
    "md1pehqupg9sye05u0eanskh8f6vquq3qthnpmdgswkaepcq6k36slxcz3j9hdrd5scw0p9gvfcexjmuc7kq5",
    "md1pehqupgfrnsvqajsz7npnjl9q0jjx992d36560s5z2248um7s8n4hh7jdf6u86jz35nag747t05eg523nc",
    "md1pehqupgvftm44a84khu7xnjjsj5pezm879rj88n344aftlmumu660qstyg3lc4kdrws5g4aqzk9cnah5cn",
    "md1pehqupgsruvktrj0d6jpx5ksd70grcpc5h3skws227dm9rcjtj4kxm2efdf9duynjzjgs6xts9xxtunh6x",
    "md1pehqupg52szwhmk07je9dvh335hz08qutp28p2qae8ehwr9h2lx632znl032fsqqk24gknhf6mrs3",
];

/// The key `@0` of both.
const XPUB: &str = "tpubDFH9dgzveyD8zTbPUFuLrGmCydNvxehyNdUXKJAQN8x4aZ4j6UZqGfnqFrD4NqyaTVGKbvEW54tsvPTK2UoSbCC1PJY8iCNiwTL3RWZEheQ";

fn encode(tie: &[&str]) -> Output {
    let mut c = Command::cargo_bin("mk").expect("mk binary");
    c.args(["encode", "--xpub", XPUB, "--origin-fingerprint", "73c5da0a"]);
    c.args(["--origin-path", "m/48'/1'/0'/2'"]);
    c.args(tie).output().expect("mk runs")
}

fn from_md1<'a>(card: &[&'a str]) -> Vec<&'a str> {
    card.iter().flat_map(|s| ["--from-md1", *s]).collect()
}

#[test]
fn keyed_card_ties_a_key_card() {
    let by_card = encode(&from_md1(&CARD));
    let by_tie = encode(&["--tie", "4bb3aabd"]);
    assert_eq!(by_card.status.code(), Some(0));
    assert!(by_card.stdout.starts_with(b"mk1"));
    assert_eq!(by_card.stdout, by_tie.stdout);
}

#[test]
fn keyed_card_with_field_02_is_refused() {
    let out = encode(&from_md1(&OLD));
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(
        err.contains("error: md1 input rejected: md1 field 0x02 is not one this release reads"),
        "{err}"
    );
}
