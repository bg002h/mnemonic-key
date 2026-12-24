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

**Check the source before installing.** At the time of writing, crates.io
offered mk-cli 0.12.1. A plain `cargo install mk-cli` can silently install
an older release. The [constellation installer](https://github.com/bg002h/mnemonic-toolkit)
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

`--policy-id-stub` is not checked against the policy: unlike `--from-md1`, it does not verify that the key is one of the card's cosigners or that its origin agrees.

## License

Dual-licensed, at your option, under the MIT License or the Unlicense (SPDX
`MIT OR Unlicense`) — see [`../../LICENSE`](../../LICENSE) and
[`../../UNLICENSE`](../../UNLICENSE).
