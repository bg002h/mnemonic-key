# Using `mk-codec` from Rust

`mk-codec` is the Rust crate implementing the mk1 format
(mnemonic-key). mk1 also has a standalone CLI, `mk` (`crates/mk-cli/`); library consumers use `mk-codec` directly, or indirectly via `mnemonic convert --from mk1=… --to xpub …`.

This chapter covers the public API surface for direct Rust use.

## Cargo dependency

```toml
[dependencies]
mk-codec = { git = "https://github.com/bg002h/mnemonic-key", tag = "mk-codec-v0.6.0" }
bitcoin = "0.32"
```

## Public surface

The crate's top-level re-exports define the integration point:

```rust
pub use consts::{
    CHUNKED_FRAGMENT_LONG_BYTES, CHUNKED_FRAGMENT_REGULAR_BYTES,
    CROSS_CHUNK_HASH_BYTES, GENERATOR_FAMILY, HRP, MAX_CHUNKS,
    MAX_PATH_COMPONENTS, MK_LONG_CONST, MK_REGULAR_CONST,
    NUMS_DOMAIN, ORIGIN_FINGERPRINT_BYTES, POLICY_ID_STUB_BYTES,
    SINGLE_STRING_LONG_BYTES, SINGLE_STRING_REGULAR_BYTES,
    XPUB_COMPACT_BYTES,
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
    vec![[0u8; 4]],                                   // policy_id_stubs (non-empty)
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
the card's BCH-checksummed strings. Every v0.1 card is larger than one
string holds, so it is always chunked into at least two strings, usually
a long-code chunk followed by a regular-code one (`MK_LONG_CONST` /
`MK_REGULAR_CONST`); see the BIP draft's chunking section.

Low-level callers of `mk_codec::bytecode::encode_path` now receive a
`Result<Vec<u8>, mk_codec::Error>`. Use
`let bytes = mk_codec::bytecode::encode_path(&card.origin_path)?;` to
propagate a depth or component error. Valid paths retain their original bytes.

## Decoding an mk1 card

```rust
use mk_codec::decode;

let card = decode(&[
    "mk1qprsqhpqqsq3cqtsleeutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qp3yxg3dpe854wq4",
    "mk1qprsqhpp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nwa2n977sw6zh34rma0nh",
])?;

println!("origin (master) fingerprint: {:?}", card.origin_fingerprint);
println!("origin path: {}", card.origin_path);
println!("xpub: {}", card.xpub);
println!("policy_id_stubs: {} stub(s)", card.policy_id_stubs.len());
```

`origin_fingerprint` is `Option<Fingerprint>` (None when the card
was emitted in privacy-preserving mode); `policy_id_stubs` is
`Vec<[u8; 4]>` (always non-empty after a successful decode).

## Validating a decoded card

`decode` reads every card a conformant encoder could have written, including cards minted before
mk-codec 0.6.0 whose key origin breaks a rule `encode` now enforces (a depth-0 key with a nonzero parent fingerprint or an origin fingerprint that is not its own, or a depth-1 key whose origin fingerprint is not its parent fingerprint). `KeyCard::validate()` applies every rule `encode` enforces and
returns `Error::MasterParentFingerprintNonzero`, `Error::MasterFingerprintMismatch` or `Error::OriginParentFingerprintMismatch` for such a card.
Call it before trusting a decoded card's origin; `mk verify` does, and exits 2 (an invalid input) on the error.

## Cross-binding with md-codec

Each mk1 card carries one or more 4-byte `policy_id_stub`s. The stub is the top
4 bytes of a 16-byte canonical wallet identity, and **which identity depends on
the FORM of the md1 card** (`SPEC_mk_v0_1.md` §3.3):

| md1 form | identity |
| --- | --- |
| keyed wallet policy (`is_wallet_policy()`) | `md_codec::compute_wallet_policy_id` |
| keyless template | `md_codec::compute_wallet_descriptor_template_id` |

Toolkits combining mk-codec with md-codec compute the stub on the policy side
and embed it on the key side, so mismatched cards can be detected:

```rust
let descriptor = md_codec::decode_md1_string(md1)?;
let id = if descriptor.is_wallet_policy() {
    *md_codec::compute_wallet_policy_id(&descriptor)?.as_bytes()
} else {
    *md_codec::compute_wallet_descriptor_template_id(&descriptor)?.as_bytes()
};
let md_stub: [u8; 4] = id[..4].try_into().unwrap();
assert!(mk_card.policy_id_stubs.contains(&md_stub));
```

**Corrected 2026-08-21 (R6/F2).** This section previously described the stub as
"the first 4 bytes of `SHA-256(canonical wallet-policy preimage)`" and showed
`md_codec::compute_policy_id_stub(&md_template, &xpubs)`. **No such function has
ever existed** — md-codec exposes `compute_wallet_policy_id` and
`compute_wallet_descriptor_template_id` — so the example did not compile, and
the formula was wrong under every rule this project has shipped. The reference
implementation is `mk-cli`'s `decode_md1_card`.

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
`KeyCard::canonical_payload_bytes()` returns it (without the depth-0 key
rules of `validate()`, so a decoded legacy card still has an identity), and
`KeyCard::from_canonical_payload_bytes(&[u8])` is its inverse.
The crate ships a `gen_mk_vectors` binary target (`src/bin/`) for
fixture regeneration; it is a maintainer tool, not a library module
(no `mk_codec::bin` import path).

## Stability

The manifest above pins the tag `mk-codec-v0.6.0`, the latest tagged
release (also published on crates.io), which the `KeyCard::validate()`
section describes.
Semver-major bumps may break the API. Track the
crate's CHANGELOG for breaking changes; minor bumps add features
without breaking existing callers.

For non-Rust consumers, `mnemonic convert --from mk1=… --to xpub
--to fingerprint --to path` is the cross-language integration point;
see [the `mnemonic convert` reference](https://github.com/bg002h/mnemonic-toolkit/blob/master/docs/manual/src/40-cli-reference/41-mnemonic.md).
