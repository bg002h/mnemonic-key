# mk-cli

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Every version published so far is an early build, including
> those that GitHub or this page calls a release. Backward compatibility is not
> guaranteed: a later build may change commands, file formats and card formats,
> and may not read what an earlier one made. Nor is it guaranteed that the
> software and its downloads stay available.

Standalone CLI for the **mk1** (mnemonic-key) backup format. `mk` keeps `encode` and `decode`. Verbs that several formats share belong to the toolkit (`mnemonic`). `repair` moves first: `mk repair` is planned for removal, and `mnemonic repair <mk1 strings>` repairs mk1 strings today. `inspect`, `verify`, `address` and `derive` are candidates to move later. `vectors`, `gui-schema` and `gen-man` describe `mk` itself and stay. Full table: [Which tool owns which verb](https://github.com/bg002h/mnemonic-toolkit/blob/master/docs/manual/src/50-comparing/51-format-decision.md#which-tool-owns-which-verb).

The canonical user-facing reference is the m-format-star user manual at
[`mnemonic-toolkit/docs/manual/src/40-cli-reference/44-mk-cli.md`](https://github.com/bg002h/mnemonic-toolkit/blob/master/docs/manual/src/40-cli-reference/44-mk-cli.md).
For the underlying Rust API of `mk-codec`, see
[`docs/MK_CODEC_RUST_API.md`](../../docs/MK_CODEC_RUST_API.md) in this
repo.

## Build and install

```sh
cargo install --locked --path crates/mk-cli   # from the workspace root
mk --help
```

**Do not `cargo install mk-cli` from crates.io:** at the time of writing the
newest release there is 0.12.1, and cargo installs it without a warning. The [constellation installer](https://github.com/bg002h/mnemonic-toolkit)
installs the current release binary instead.

## The wallets a key card names

A key card may name the wallets its key serves, by a 4-byte wallet tie each.
`mk encode` asks for the choice:

- `--from-md1` / `--from-md1-set`: a policy card (md1) that holds every key of
  the wallet. `mk` works the tie out and checks that the key and its origin are
  that wallet's.
- `--tie HEX`: the tie as another tool printed it. It is not checked against
  the policy.
- `--untied`: a shorter card that names no wallet.

A policy card that lacks a key names no wallet yet and is refused.

Without a policy card `mk` cannot tell whether the path and the fingerprint belong
to the key. It takes them as given and says so. With a wrong path or fingerprint a
signer may not find its key, and `mk address` may give addresses that the wallet
does not watch. So compare both with what the wallet shows; an address that agrees
does not prove them.

## What `mk verify --from-md1` checks

Provide each chunk of every policy, or its file with `--from-md1-set`. Every
policy card must hold all keys of its wallet (else exit 2). The card's key and
its origin are compared with the policy, and each policy's tie must be on the
card; a difference is a mismatch (exit 1). A card that names no wallet passes
when its key and path are the policy's, and `mk` says that only they were
compared.

The master fingerprint is compared when both cards hold one. When it was compared
with nothing, a note on stderr says so and the OK line does not call it a match.
A signer finds its key by the fingerprint, so compare it with the wallet then. A key
at depth 0 or 1 proves its fingerprint, and nothing is said.

Successful `--json` output includes `membership` in policy input order, one
object per policy, e.g.
`{"wallet_tie":"7cb27ebf","result":"checked","fingerprint_compared":true}`.
`checked` means the key is the policy's and the card names that wallet;
`key_only` means the key is the policy's and the card names no wallet. Neither
proves that the holder can sign. `fingerprint_compared` is `true` when both the
card and this policy hold a master fingerprint for the key, and they are equal. A bare `--tie` creates no entry. The field is
absent without a policy. Treat a missing result as unknown.

## Wrong characters, and older plates

`mk` puts right up to 4 wrong characters in each string and says so (exit status 16
is added). With 5 or more, a string can rarely be read as another valid one; a hash
over the whole card stands behind that. Compare what `mk` reads with the wallet.

A plate made by an `mk` before 0.24.0 (its strings begin `mk1q`) has version 0.
That is no fault: `mk` 0.23.0 reads it. Download it from its release page,
[`mk-cli-v0.23.0`](https://github.com/bg002h/mnemonic-key/releases/tag/mk-cli-v0.23.0);
crates.io does not have it. Newer releases refuse the plate and say so.

## License

Dual-licensed, at your option, under the MIT License or the Unlicense (SPDX
`MIT OR Unlicense`) — see [`../../LICENSE`](../../LICENSE) and
[`../../UNLICENSE`](../../UNLICENSE).
