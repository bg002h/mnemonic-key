//! `mk encode --from-md1`: one value is one md1 string, and one policy card may
//! be several strings. They are grouped by the chunk-set id of their headers,
//! and each group names one wallet. (A template names none: see
//! `encode_from_keyless_md1_is_refused` in `wallet_tie.rs`.)

use std::process::{Command, Output};

use assert_cmd::cargo::CommandCargoExt;

/// `@0` of both policies.
const XPUB: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";

/// `wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))` with two keys at `m/48'/0'/0'/2'`.
const KEYED_POLICY_A_CHUNKS: [&str; 5] = [
    "md1ps5ss3qqypfdsssj5qqcyxppgtcgu79mg9d2h0xd6dw9yqqqqqq9m5rru59sg8ujjpvj8vjsdd",
    "md1ps5ss3q9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs6806lhaes9lww0utxdwn8q",
    "md1ps5ss3qtapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jnqqqqqqyevrqndn6jp35lg09y",
    "md1ps5ss3qd9rllcf36szwcer8h73mk4csl2yu529qqleaqk0gwfmsrmrwqjfp9q79j4slhxp3rhg",
    "md1ps5ss3qj3vzpkjnmfvwrkyx47dy9h67qjg38enum27e2ttzcw4e9lwxqfytcxvah29jql",
];

/// The same two keys at threshold 1.
const KEYED_POLICY_B_CHUNKS: [&str; 5] = [
    "md1pafzh3qqypfdsssj5qqcyxqpgtcgu79mg9d2h0xd6dw9yqqqqqq9m5rru59sgr3ynyl7pxypld",
    "md1pafzh3q9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs6806lhaesjcxnnn7fxrv5n",
    "md1pafzh3qtapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jnqqqqqqyevrqy2m8wwym59skh",
    "md1pafzh3qd9rllcf36szwcer8h73mk4csl2yu529qqleaqk0gwfmsrmrwqjfp9qfz6gvszf2uuym",
    "md1pafzh3qj3vzpkjnmfvwrkyx47dy9h67qjg38enum27e2ttzcw4e9lwxqfvt9vnhf854aw",
];

/// The ties of the two, from the wallet tie spec's own script (`tie2.py`).
const TIE_A: [u8; 4] = [0x7d, 0x0c, 0x6b, 0x00];
const TIE_B: [u8; 4] = [0x89, 0xb8, 0x53, 0x38];

fn encode_with_md1(md1s: &[&str]) -> Output {
    let mut c = Command::cargo_bin("mk").unwrap();
    c.args(["encode", "--xpub", XPUB, "--origin-path", "m/48'/0'/0'/2'"]);
    c.args(["--origin-fingerprint", "73c5da0a"]);
    for m in md1s {
        c.args(["--from-md1", m]);
    }
    c.output().unwrap()
}

/// The ties on the card, read back by decoding the strings.
fn ties_from_md1(md1s: &[&str]) -> Vec<[u8; 4]> {
    let out = encode_with_md1(md1s);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let strings: Vec<&str> = stdout.lines().collect();
    mk_codec::decode(&strings).unwrap().wallet_ties
}

#[test]
fn four_chunks_are_one_card() {
    assert_eq!(ties_from_md1(&KEYED_POLICY_A_CHUNKS), [TIE_A]);
    assert_eq!(ties_from_md1(&KEYED_POLICY_B_CHUNKS), [TIE_B]);
}

/// Two sets are two wallets, in any order of the strings, also interleaved.
#[test]
fn chunk_sets_group_by_set_id() {
    let (a, b) = (KEYED_POLICY_A_CHUNKS, KEYED_POLICY_B_CHUNKS);
    let interleaved: Vec<&str> = (0..5).flat_map(|i| [b[4 - i], a[i]]).collect();
    for all in [[a, b].concat(), [b, a].concat(), interleaved] {
        assert_eq!(ties_from_md1(&all), [TIE_A, TIE_B]);
    }
}

/// An incomplete chunk set is refused, not named from the chunks that were
/// there. "3 were given" and not 1: the three were grouped.
#[test]
fn incomplete_chunk_set_is_refused() {
    let out = encode_with_md1(&KEYED_POLICY_A_CHUNKS[..3]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("a string is missing: this policy card has 5 strings, and 3 were given"),
        "{stderr}"
    );
}
