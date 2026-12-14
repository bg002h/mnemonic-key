# mk-cli

Standalone CLI for the **mk1** (mnemonic-key) backup format. `mk` keeps `encode` and `decode`. Verbs that several formats share belong to the toolkit (`mnemonic`). `repair` moves first: `mk repair` is planned for removal, and `mnemonic repair <mk1 strings>` repairs mk1 strings today. `inspect`, `verify`, `address` and `derive` are candidates to move later. `vectors`, `gui-schema` and `gen-man` describe `mk` itself and stay. Full table: [Which tool owns which verb](https://github.com/bg002h/mnemonic-toolkit/blob/master/docs/manual/src/50-comparing/51-format-decision.md#which-tool-owns-which-verb).

The canonical user-facing reference is the m-format-star user manual at
[`mnemonic-toolkit/docs/manual/src/40-cli-reference/44-mk-cli.md`](https://github.com/bg002h/mnemonic-toolkit/blob/master/docs/manual/src/40-cli-reference/44-mk-cli.md).
For the underlying Rust API of `mk-codec`, see
[`docs/MK_CODEC_RUST_API.md`](../../docs/MK_CODEC_RUST_API.md) in this
repo.

## Build and install

```sh
cargo install --path crates/mk-cli   # from the workspace root
mk --help
```

**Do not `cargo install mk-cli` from crates.io:** the newest release there is
0.12.1, several releases behind this crate, and cargo installs it without a
warning. The [constellation installer](https://github.com/bg002h/mnemonic-toolkit)
installs the current release binary instead.

## What `mk verify --from-md1` checks

Provide each chunk of every policy. A key missing from a complete list,
this key repeated in two slots, or a conflicting path or shared master
fingerprint returns a mismatch (exit 1). A keyless or partial list without
this key permits only a stub comparison.

Successful `--json` output includes `membership` in policy input order, one
object per policy, e.g. `{"policy_id_stub":"559e64b2","result":"stub_only"}`.
`checked` means this key matched one listed slot and passed the applicable
origin checks. It does not prove the wallet is complete or the holder can
sign. `stub_only` means membership is unknown even if `ok` is true.
A bare `--policy-id-stub` creates no entry. The field is absent without
`--from-md1`. Treat a missing result as unknown.

## Binding to an md1 card at wire version 8

`mk encode --from-md1` and `--from-md1-set` decode the md1 card with md-codec
0.42.0, the newest md-codec on crates.io, which reads md1 **wire version 4
only**. A version-8 md1 card (a taproot policy with Liana's unspendable internal
key, minted by `md compose --unspendable liana` and `md encode`) is refused:

```text
error: md1 input rejected: wire-format version mismatch: got 8, expected 4
```

To bind such a card, compute its stub with `md` and pass it with
`--policy-id-stub`. The stub is the first 4 bytes of the card's identity, and
which identity depends on the card's form (`docs/MK_CODEC_RUST_API.md`,
"Cross-binding with md-codec"). `md inspect <md1 strings>` prints both:

- `wallet-policy-mode: true` (a keyed card): the stub is
  `wallet-policy-id-fingerprint` without its `0x`.
- `wallet-policy-mode: false` (a keyless template): the stub is the first 8 hex
  characters of `wallet-descriptor-template-id`. (The
  `wallet-policy-id-fingerprint` line is **not** the stub here.)

```sh
md inspect md1crfd...   # wallet-policy-mode: false
                        # wallet-descriptor-template-id: 8bf33586b29f...
mk encode --xpub xpub6DXu... --origin-fingerprint 73c5da0a \
  --origin-path "m/48'/0'/0'/2'" --policy-id-stub 8bf33586
```

`--policy-id-stub` is not checked against the policy: unlike `--from-md1`, it
does not verify that the key is one of the card's cosigners or that its origin
agrees. Check that yourself (`md inspect` lists the card's origins)
before engraving.

## License

Dual-licensed, at your option, under the MIT License or the Unlicense (SPDX
`MIT OR Unlicense`) — see [`../../LICENSE`](../../LICENSE) and
[`../../UNLICENSE`](../../UNLICENSE).
