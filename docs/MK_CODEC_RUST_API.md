# Using `mk-codec` from Rust

`mk-codec` is the Rust crate implementing the mk1 format
(mnemonic-key). mk1 also has a standalone CLI, `mk` (`crates/mk-cli/`); library consumers use `mk-codec` directly, or indirectly via `mnemonic convert --from mk1=… --to xpub …`.

This chapter covers the public API surface for direct Rust use.

## Cargo dependency

```toml
[dependencies]
mk-codec = { git = "https://github.com/bg002h/mnemonic-key", tag = "mk-codec-v0.10.0" }
bitcoin = "0.32"
```

mk-codec 0.8.0 and older write and read `mk1` version 0 only: this version
refuses their cards, and they refuse its cards.

## Public surface

The crate's top-level re-exports define the integration point:

```rust
pub use consts::{
    CHUNKED_FRAGMENT_LONG_BYTES, CHUNKED_FRAGMENT_REGULAR_BYTES,
    CROSS_CHUNK_HASH_BYTES, GENERATOR_FAMILY, HRP, MAX_CHUNKS,
    MAX_PATH_COMPONENTS, MK_LONG_CONST, MK_REGULAR_CONST,
    NUMS_DOMAIN, ORIGIN_FINGERPRINT_BYTES,
    SINGLE_STRING_LONG_BYTES, SINGLE_STRING_REGULAR_BYTES,
    WALLET_TIE_BYTES, WIRE_VERSION, XPUB_COMPACT_BYTES,
};
pub use error::{Error, Result};
pub use key_card::{KeyCard, decode, encode, encode_with_chunk_set_id};
pub use string_layer::derive_chunk_set_id;
```

`derive_chunk_set_id(canonical_bytecode: &[u8]) -> u32` (new in 0.5.0) is the
rule `encode` applies by default: the top 20 bits of
`SHA-256(canonical_bytecode)`, MSB-first. It is exposed so a caller can predict
or reproduce an encoding's `chunk_set_id` without re-encoding. See DECISIONS
D-16 for why the default is derived rather than drawn from entropy.

## Encoding an mk1 card from a `KeyCard`

`KeyCard` is `#[non_exhaustive]`, so external callers must construct
it via `KeyCard::new(...)`:

```rust
use bitcoin::bip32::{DerivationPath, Fingerprint, Xpub};
use mk_codec::{KeyCard, encode};

let xpub: Xpub = "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V".parse().unwrap();
let card = KeyCard::new(
    vec![[0x7c, 0xb2, 0x7e, 0xbf]],                   // wallet_ties (empty: the card names no wallet)
    Some(Fingerprint::from([0x73, 0xc5, 0xda, 0x0a])), // origin_fingerprint (None for privacy-preserving mode)
    "m/84'/0'/0'".parse::<DerivationPath>().unwrap(),  // origin_path
    xpub,                                              // xpub: bitcoin::bip32::Xpub
);

let strings: Vec<String> = encode(&card)?;
for s in strings {
    println!("{s}");
}
```

The function takes `&KeyCard` (borrows, doesn't consume) and returns
the card's BCH-checksummed strings. Every card is larger than one
string holds, so it is always chunked into at least two strings, usually
a long-code chunk followed by a regular-code one (`MK_LONG_CONST` /
`MK_REGULAR_CONST`); see the BIP draft's chunking section.

To write the path in its short form, set `card.short_path = true` after
`KeyCard::new`. `encode` refuses it (`Error::NoShortPath`) when
`mk_codec::bytecode::encode_short_path` gives `None`. A card from `decode`
keeps the form it had.

Low-level callers of `mk_codec::bytecode::encode_path` now receive a
`Result<Vec<u8>, mk_codec::Error>`. Use
`let bytes = mk_codec::bytecode::encode_path(&card.origin_path)?;` to
propagate a depth or component error. Valid paths retain their original bytes.

## Decoding an mk1 card

```rust
use mk_codec::decode;

let card = decode(&[
    "mk1pprsqhpqpcq3cqtsleeutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qne0gtsc9qgqfctj",
    "mk1pprsqhpp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6ndxy336rh8wnmcqn8y8zl",
])?;

println!("origin (master) fingerprint: {:?}", card.origin_fingerprint);
println!("origin path: {}", card.origin_path);
println!("xpub: {}", card.xpub);
println!("wallet ties: {}", card.wallet_ties.len());
```

`origin_fingerprint` is `Option<Fingerprint>` (None when the card
was emitted in privacy-preserving mode); `wallet_ties` is
`Vec<[u8; 4]>`, strictly ascending after a successful decode, and empty for a
card that names no wallet. `encode` sorts the ties and drops a repeated one;
it refuses more than 255.

## Validating a decoded card

`decode` reads every card that an encoder of version 1 writes, and refuses one that breaks a key rule `encode` enforces: a depth-0 key with a nonzero parent fingerprint (`Error::MasterParentFingerprintNonzero`) or an origin fingerprint that is not its own (`Error::MasterFingerprintMismatch`), or a depth-1 key whose origin fingerprint is not its parent fingerprint (`Error::OriginParentFingerprintMismatch`).
So a card that `decode` returned needs no further check. `KeyCard::validate()` applies every rule `encode` enforces to a card that your program built itself.

`decode` puts right up to 4 wrong characters in each string **without saying so**. A
program that shows a card to a person should call `string_layer::decode_string` on
each string first and report `corrections_applied`, as `mk` does. More than 4 wrong
characters can, rarely, be read as another valid string; the hash over the whole card
stands behind that. Compare what is read with the wallet.

## Naming a wallet with md-codec

A card may carry up to 255 wallet ties, 4 bytes each. A tie names a wallet by
its addresses and its keys (`SPEC_mk_v0_1.md` §3.3), whatever policy card it
came from, and only a policy card that holds every key has one. md-codec (0.55.0
or later, feature `derive`) computes it:

```rust
// md1: &[&str], all strings of one policy card; with keys it never fits one.
let descriptor = md_codec::reassemble(md1)?;
let tie: [u8; 4] = md_codec::compute_wallet_tie(&descriptor)?;
assert!(mk_card.wallet_ties.contains(&tie));
```

It is the one implementation of the rule; do not write a second one. An untied
card does not say which wallet it serves: compare its key and its path with the
policy instead. The reference use is `mk-cli`'s `decode_md1_card`.

## Modules

- **`consts`** — wire-format constants (HRP `mk`, byte sizes, BCH
  generator constants, NUMS domain).
- **`bytecode`** — the bit-level layout under the BCH layer.
- **`string_layer`** — the alphabet / chunking / checksum machinery.
- **`key_card`** — the high-level `KeyCard` struct, `encode`, `decode`.
- **`error`** — the `Error` and `Result` types.
- **`test_vectors`** — the v0.1 conformance corpus as JSON text
  (`V0_1_JSON`) and the `chunk_set_id` extension corpus (`csid_ext`).

`KeyCard` also exposes its canonical pre-chunking bytecode:
`KeyCard::canonical_payload_bytes()` returns it, or the error of `validate()`, and
`KeyCard::from_canonical_payload_bytes(&[u8])` is its inverse.
The crate ships a `gen_mk_vectors` binary target (`src/bin/`) for
fixture regeneration; it is a maintainer tool, not a library module
(no `mk_codec::bin` import path).

## Stability

The manifest above follows `main`, because no tagged release and none on
crates.io writes `mk1` version 1 yet.
Semver-major bumps may break the API. Track the
crate's CHANGELOG for breaking changes; minor bumps add features
without breaking existing callers.

For non-Rust consumers, `mnemonic convert --from mk1=… --to xpub
--to fingerprint --to path` is the cross-language integration point;
see [the `mnemonic convert` reference](https://github.com/bg002h/mnemonic-toolkit/blob/master/docs/manual/src/40-cli-reference/41-mnemonic.md).
