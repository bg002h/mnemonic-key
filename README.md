# Mnemonic Key (MK)

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Every version published so far is an early build, including
> those that GitHub or this page calls a release. Backward compatibility is not
> guaranteed: a later build may change commands, file formats and card formats,
> and may not read what an earlier one made. Nor is it guaranteed that the
> software and its downloads stay available.

A specification for backing up bitcoin extended public keys (xpubs) on durable media (paper, steel) in a form that is compact, can be copied by hand, and corrects up to 4 wrong characters in each string. Designed to engrave alongside a [Mnemonic Descriptor (MD)](https://github.com/bg002h/descriptor-mnemonic) policy card for foreign-xpub multisig recovery.

> **Status: version 1 of the format, first released in mk-codec 0.9.0 and mk-cli 0.24.0.**
> The wire format follows the closure design at
> [`docs/superpowers/specs/2026-04-29-mk1-open-questions-closure-design.md`](docs/superpowers/specs/2026-04-29-mk1-open-questions-closure-design.md)
> and may still change before the software reaches v1;
> [`crates/mk-codec`](crates/mk-codec/) provides a working
> `KeyCard` ↔ `Vec<String>` round-trip with BCH error correction and
> a canonical 65-vector conformance corpus (27 clean + 38 negative), and
> [`crates/mk-cli`](crates/mk-cli/) builds the `mk` CLI. Pre-BIP-submission audit
> items remain — see [`design/FOLLOWUPS.md`](design/FOLLOWUPS.md).

MK is the third format in a triad of codex32-derived bitcoin backup formats:

| Format | HRP | Purpose | Spec |
|---|---|---|---|
| Mnemonic Secret | `ms1` | BIP-39 entropy and other secret material (single string or K-of-N shares) | [`bg002h/mnemonic-secret`](https://github.com/bg002h/mnemonic-secret), on [BIP 93](https://github.com/bitcoin/bips/blob/master/bip-0093.mediawiki) codex32 |
| Mnemonic Descriptor | `md1` | Wallet-policy template | [`bg002h/descriptor-mnemonic`](https://github.com/bg002h/descriptor-mnemonic) |
| Mnemonic Key | `mk1` | Extended public keys | this repo |

All three use BIP 93's BCH plumbing (same generator polynomials, same alphabet). md1 and mk1 each carry a forked copy with HRP-mixing and a per-format target residue for domain separation; ms1 uses BIP 93 codex32 directly (Andrew Poelstra's `rust-codex32`, vendored into ms-codec), with no per-format residue.

## Why MK?

[MD](https://github.com/bg002h/descriptor-mnemonic) encodes the BIP 388 wallet-policy template (the `@N`-placeholder shape), but not the xpubs that map placeholders to keys. For wallets where the user holds every seed, MD's omission is fine — the seeds reconstruct the xpubs. For **foreign-xpub multisig** (the user is one of N cosigners and doesn't hold all seeds), MD alone is insufficient: the missing xpubs must come from somewhere at recovery time.

MK fills that gap with separate per-cosigner cards. Each cosigner backs up their own xpub on its own card, atomically, and the card may name the wallets the xpub serves by a 4-byte wallet tie each. Cosigners can hand their MK card to a wallet creator without revealing other cosigners' xpubs.

## Repository contents

```
.
├── bip/
│   └── bip-mnemonic-key.mediawiki     ← BIP draft (content-complete; pre-submission audit)
├── crates/
│   ├── mk-codec/                       ← Rust reference implementation (library)
│   └── mk-cli/                         ← the `mk` CLI binary
├── docs/
│   └── MK_CODEC_RUST_API.md            ← mk-codec Rust API guide
├── design/
│   ├── DECISIONS.md                    ← rolling design-decisions log (D-1..D-16, Q-1..Q-10 closed)
│   ├── FOLLOWUPS.md                    ← deferred items + pre-bip-submission audit gates
│   └── SPEC_mk_v0_1.md                 ← wire-format spec (post-closure)
├── CHANGELOG.md                        ← pointer to the per-crate changelogs
├── LICENSE
└── README.md
```

## Where to start reading

- **For format users / implementers**: [`bip/bip-mnemonic-key.mediawiki`](bip/bip-mnemonic-key.mediawiki) is the canonical (draft) spec.
- **For the reference implementation**: [`crates/mk-codec/`](crates/mk-codec/) — Rust crate: encode/decode round-trip + 65-vector conformance corpus (27 clean + 38 negative) at [`crates/mk-codec/src/test_vectors/v0.1.json`](crates/mk-codec/src/test_vectors/v0.1.json). Its API guide is [`docs/MK_CODEC_RUST_API.md`](docs/MK_CODEC_RUST_API.md).
- **For the `mk` CLI**: [`crates/mk-cli/`](crates/mk-cli/) — install with `cargo install --locked --path crates/mk-cli`; the user reference is the toolkit manual chapter linked from [`crates/mk-cli/README.md`](crates/mk-cli/README.md).
- **For why the design is the way it is**: [`design/DECISIONS.md`](design/DECISIONS.md) walks through D-1..D-16 (the 2026-04-29 design discussion plus closures of Q-1..Q-10). [`design/SPEC_mk_v0_1.md`](design/SPEC_mk_v0_1.md) is the post-closure wire-format spec.
- **For deferred work**: [`design/FOLLOWUPS.md`](design/FOLLOWUPS.md) — pre-BIP-submission audit gates and cross-repo coordination items.

## Man pages

`mk` ships man pages generated from its own clap definition — the same source as `--help` — so they cannot drift from the binary. Three ways to install them:

1. **Automatic (default).** The [constellation installer](https://github.com/bg002h/mnemonic-toolkit) installs them alongside the binary into `~/.local/share/man/man1` — no sudo, no system files:

   ```sh
   sh -c "$(curl -fsSL https://raw.githubusercontent.com/bg002h/mnemonic-toolkit/master/scripts/install.sh)"
   ```

   Then `man mk` works (and `man mk-<subcommand>` for each subcommand). Pass `--no-man` to skip, or `--man-dir <dir>` to relocate.

2. **By hand.** If you installed the binary directly (`cargo install`), emit them yourself:

   ```sh
   mk gen-man --out ~/.local/share/man/man1
   ```

3. **Download.** Each release attaches a `mk-man.tar.gz` asset — extract it into your manpath.

If `man mk` can't find them (older `man-db`, or macOS/BSD `man` that doesn't auto-read `~/.local/share/man`): `man -M ~/.local/share/man mk`.

## What is covered

- **Foreign-xpub multisig recovery**: each cosigner backs up their xpub on its own MK card. Recovery: assemble policy card (MD) + cosigner key cards (MK) → reconstruct the full descriptor → compare its wallet tie with the ties on the cards, and its first address with one you know.
- **Per-card metadata**: optional BIP 32 origin fingerprint (closure Q-8 privacy-preserving mode), derivation path (standard-table indicator, short form OR explicit-path escape hatch with a 10-component cap), 73-byte compact xpub (closure Q-7), 0 to 255 wallet ties naming the wallets the xpub serves.
- **Privacy framing**: an MK card alone enables full transaction-history reconstruction; physical security parity with seed backups is recommended (MUST NOT be photographed).

- **What correction does and does not do**: up to 4 wrong characters in a string are put right, and `mk` says so. With 5 or more, a string can rarely be read as another valid string; the hash over the whole card stands behind that. Compare what is read with the wallet.

## An older plate

A plate made by an `mk` before 0.24.0 has version 0 (its strings begin `mk1q`). That is no fault: `mk` 0.23.0 reads it. Download it from its release page, [`mk-cli-v0.23.0`](https://github.com/bg002h/mnemonic-key/releases/tag/mk-cli-v0.23.0), and check it as "Verifying your download" below says; crates.io does not have it. Newer releases refuse the plate by its number and say so. To have a card of version 1, read the old one with `mk` 0.23.0 and make a new one with `mk encode` from its key, path and fingerprint; `mk encode` asks which wallet the new card names.

## What's NOT in scope

- **Extended private keys (xprv)**: backing up secret material is BIP 93's job.
- **MuSig2 aggregate keys (BIP 327)**: future milestone, possibly its own format.
- **Embedded wallet-policy fragments**: the policy lives on the MD card; MK is key-only.

## Verifying your download

The release `mk-<version>-x86_64-linux-musl.tar.gz` and `…-aarch64-linux-musl.tar.gz`
binaries are **reproducible** — bit-for-bit rebuildable from source. Each release
attaches `SHA256SUMS.x86_64`, `SHA256SUMS.aarch64`, and `PROVENANCE.<arch>.txt`.

**Integrity** (did my download arrive intact?):

```sh
sha256sum -c SHA256SUMS.x86_64      # or SHA256SUMS.aarch64
```

**Origin** (did the project publish these checksums?): from the first release built by the signing
workflows on, every checksum file is signed with
[minisign](https://jedisct1.github.io/minisign/) by the m-format constellation's
release key (key id `EF2B8D34D8409754`, shared by every constellation repo):

```text
RWRUl0DYNI0r72HYC0ou+T/7pHEf0km3a8RWHwqGwZmIEMWtiSd4k0B5
```

| your download | checksum file | its signature |
|---|---|---|
| Linux x86_64 / aarch64, static musl (`mk-<ver>-<arch>-linux-musl.tar.gz`) | `SHA256SUMS.x86_64` / `SHA256SUMS.aarch64` | `SHA256SUMS.x86_64.minisig` / `SHA256SUMS.aarch64.minisig` |
| macOS amd64 / arm64, Windows amd64 | `SHA256SUMS.portable` | `SHA256SUMS.portable.minisig` |

Verify the signature first, then the checksum it vouches for:

```sh
minisign -Vm SHA256SUMS.x86_64 -P RWRUl0DYNI0r72HYC0ou+T/7pHEf0km3a8RWHwqGwZmIEMWtiSd4k0B5
sha256sum -c SHA256SUMS.x86_64 --ignore-missing
```

**Look at the version too.** `minisign` prints a line
`Trusted comment: mk mk-cli-v<ver> <checksum file>`. Check
that `<ver>` is the release you meant to download. Every signed release uses the
same key, so an older one offered in its place passes both commands. If the line
names another version, or none, do not use the files.

(Swap in the checksum file for your platform from the table. On macOS, where
`sha256sum` is usually absent, use `shasum -a 256 -c <file> --ignore-missing`.) A signature
proves who published the checksums; the checksum alone proves only that the
download is intact. Releases from before signing began have no `.minisig`.
The toolkit's `scripts/install.sh` runs these two commands for you when `minisign` is
installed.

**Provenance** (was it really built from this source — no hidden changes?):
independently rebuild and confirm you get the *same* hash. See
[`docs/verify-reproducibility.md`](docs/verify-reproducibility.md) for the exact
steps — in brief: `git checkout` the release commit (from `PROVENANCE.<arch>.txt`),
`docker pull ghcr.io/bg002h/repro-musl-mnemonic-key@sha256:<digest>` (the pinned,
public build image), rebuild offline, and compare to `SHA256SUMS.<arch>`. A match
proves the published binary came from this source.

**Scope:** the static-musl Linux **x86_64** and **aarch64** `mk` binaries.
(gnu, macOS/Windows, and the GUI are not yet reproducible.) Note: a local
`cargo install` / `install.sh` build is *not* bit-for-bit reproducible — the
guarantee is for the published container-built release tarballs.

## License

The specification text in this repository, the reference implementation in `crates/mk-codec/` and the `mk` program in `crates/mk-cli/` are dual-licensed, at your option, under either the [MIT License](LICENSE) or the [Unlicense](UNLICENSE) public-domain dedication — SPDX `MIT OR Unlicense`.

## Contact

Please open an [issue](https://github.com/bg002h/mnemonic-key/issues). Issues are public: never put a seed, a private key or an xpub in one.

## Related work

- [Mnemonic Descriptor (MD)](https://github.com/bg002h/descriptor-mnemonic) — sibling repo for the wallet-policy-template format.
- [BIP 93 — codex32](https://github.com/bitcoin/bips/blob/master/bip-0093.mediawiki) — Andrew Poelstra. Provides the BCH plumbing MK reuses.
- [BIP 32 — Hierarchical Deterministic Wallets](https://github.com/bitcoin/bips/blob/master/bip-0032.mediawiki) — defines the xpub serialization MK encodes.
- [BIP 380 — Output Descriptors](https://github.com/bitcoin/bips/blob/master/bip-0380.mediawiki) — origin notation `[fp/path]xpub`.
- [BIP 388 — Wallet Policies](https://github.com/bitcoin/bips/blob/master/bip-0388.mediawiki) — the placeholder-template framing MD encodes.
