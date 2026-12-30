# `mk1` Design Spec — Mnemonic Key card

**Status:** wire version 1. The Q-1..Q-10 closures landed 2026-04-29 (see [closure design](../docs/superpowers/specs/2026-04-29-mk1-open-questions-closure-design.md) for fresh-eyes rationale) and made version 0. Version 1 (2026-12-24) replaces the Policy ID stubs of version 0 by optional wallet ties (§3.3); readers of version 1 refuse version 0 by name. Implementation work of version 0 tracked in [`IMPLEMENTATION_PLAN_mk_v0_1.md`](./IMPLEMENTATION_PLAN_mk_v0_1.md).
**Companion documents:**
- Closure design (locks for Q-1..Q-10): [`docs/superpowers/specs/2026-04-29-mk1-open-questions-closure-design.md`](../docs/superpowers/specs/2026-04-29-mk1-open-questions-closure-design.md)
- Decisions log: [`DECISIONS.md`](./DECISIONS.md)
- Implementation plan: [`IMPLEMENTATION_PLAN_mk_v0_1.md`](./IMPLEMENTATION_PLAN_mk_v0_1.md)
- Follow-ups: [`FOLLOWUPS.md`](./FOLLOWUPS.md)
- MD BIP draft (sibling repo): [`bip-mnemonic-descriptor.mediawiki`](https://github.com/bg002h/descriptor-mnemonic/blob/main/bip/bip-mnemonic-descriptor.mediawiki)
- MD design docs (sibling repo): [`design/`](https://github.com/bg002h/descriptor-mnemonic/tree/main/design)

This document specifies the wire format for `mk1`-prefixed strings. All ten v0.1 open questions are closed; pre-BIP-submission audit items (NUMS structural audit, HRP `mk` collision check, BIP cross-reference completeness, decoder Error-variant ↔ negative-vector parity) are tracked in `FOLLOWUPS.md` at tier `pre-bip-submission`.

---

## §1. Scope

`mk1` encodes one extended public key (xpub) plus its origin metadata, in a codex32-derived BCH-checksummed string designed to engrave alongside MD-encoded policy cards. The intended use case is foreign-xpub multisig recovery: one cosigner backs up their xpub on its own card, separate from the policy card and from other cosigners' xpubs.

In scope:

- BIP 32 extended public keys (no extended private keys).
- BIP 380 origin notation (fingerprint + derivation path).
- Up to 255 wallet ties, each naming a wallet this xpub serves; or none.
- Single-string and chunked encodings (mirroring `md1`'s chunk-type taxonomy).

Out of scope:

- Extended private keys (xprv). Backing up secret material is BIP 93's job.
- BIP 327 MuSig2 aggregate keys. Future milestone.
- Embedded wallet-policy fragments. Wallet-policy belongs on the MD card; mk1 is key-only.
- Watch-only descriptor reconstruction. mk1 is a key backup; the descriptor reassembly happens at recovery time using policy card + N key cards.

## §2. String Layer

### 2.1 HRP

`mk` (lowercase, 2 characters). Separator is `1` per BIP 173, giving the prefix `mk1`.

An mk1 string contains only ASCII characters: the HRP, the separator and the BIP 173 bech32 alphabet, all in one case (BIP 93). Decoders MUST refuse any other character, including a non-ASCII letter whose Unicode lowercase is ASCII (e.g. U+212A KELVIN SIGN), and MUST NOT apply Unicode case folding.

### 2.2 BCH plumbing

mk1 reuses BIP 93 (codex32) BCH generator polynomials verbatim. Per **D-10** in `DECISIONS.md`, this preserves codex32's error-correction guarantees without requiring an independent polynomial search.

Domain separation between mk1, md1, and ms1 (codex32) is provided by:

1. **HRP-mixing** (BIP 173-style HRP expansion folded into the polymod's initial state).
2. **Per-format target residue constants**, NUMS-derived from a per-format domain string.

### 2.3 NUMS-derived target constants

Locked per closure Q-1:

```text
domain_string         = b"shibbolethnumskey"   (17 bytes ASCII)
MK_REGULAR_CONST      = 0x1062435f91072fa5c    (65 bits)
MK_LONG_CONST         = 0x41890d7e441cbe97273  (75 bits)
```

Reproducer (anyone can run independently to verify):

```python
import hashlib
h = hashlib.sha256(b"shibbolethnumskey").digest()
MK_REGULAR_CONST = int.from_bytes(h, 'big') >> (256 - 65)  # = 0x1062435f91072fa5c
MK_LONG_CONST    = int.from_bytes(h, 'big') >> (256 - 75)  # = 0x41890d7e441cbe97273
```

Cross-check: applying the same procedure to `b"shibbolethnums"` reproduces md1's published `T_REGULAR = 0x0815c07747a3392e7` and `T_LONG = 0x205701dd1e8ce4b9f47`, confirming derivation correctness.

The string itself is the audit trail (NUMS — "Nothing Up My Sleeve"): any reader can recompute the SHA-256 and verify the constants follow from it.

### 2.4 Length envelope

Capacity numbers (mirror md1; concrete identifiers from `crates/mk-codec/src/consts.rs`):

```text
single-string regular code:    48 bytes payload   (SINGLE_STRING_REGULAR_BYTES)
single-string long code:       56 bytes payload   (SINGLE_STRING_LONG_BYTES)
chunked-fragment regular code: 45 bytes per fragment   (CHUNKED_FRAGMENT_REGULAR_BYTES)
chunked-fragment long code:    53 bytes per fragment   (CHUNKED_FRAGMENT_LONG_BYTES)
max chunks per card:           32                  (MAX_CHUNKS)
cross-chunk integrity hash:    SHA-256(canonical_bytecode)[0..4]   (4 bytes)
```

mk1's smallest valid bytecode (1-byte header + std-table path indicator + 73-byte compact xpub, no tie, fingerprint omitted) is `1 + 1 + 73 = 75 bytes` — already above `SINGLE_STRING_LONG_BYTES = 56`. **Every conforming mk1 KeyCard therefore encodes as a chunked card** (a card with one tie and a fingerprint is 84 bytes, one without a tie 79; both land in 2 chunks). The `SingleString` chunk-type variant is reserved for future format extensions whose bytecode could shrink below 56 bytes (e.g., the Compact-65 mode discussed in §3.6); it is wire-defined for forward compatibility but unreachable for encoders of version 1.

With up to 32 long-code chunks, an mk1 card can encode up to `32 × 53 − 4 = 1692` bytes of canonical bytecode — vastly above any plausible mk1 payload.

### 2.5 String-layer header

mk1's string-layer header structure mirrors md1's exactly (per D-14). Two variants:

**Single-string header** (2 chars):

```text
char 0:  version       (5 bits)   — 1; decoders MUST reject every other version
char 1:  type = 0x00   (5 bits)   — SingleString
```

**Chunked header** (8 chars):

```text
char 0:    version          (5 bits)
char 1:    type = 0x01      (5 bits)   — Chunked
chars 2-5: chunk_set_id     (20 bits, derived per-encoding)
char 6:    total_chunks     (5 bits, semantic range 1..=32, encoded as count − 1)
char 7:    chunk_index      (5 bits, range 0..total_chunks)
```

The version in the string header and the version in the content (§3.1) MUST be the same number. A decoder MUST refuse a card where they differ (`Error::VersionDisagrees`).

**Wire encoding for `total_chunks`:** the 5-bit field carries `count − 1` so the semantic range `1..=32` maps onto the wire range `0..=31`. Encoders MUST emit `count − 1`; decoders MUST add 1 after reading the 5-bit field. (A literal "1..=32" wire encoding is impossible because a 5-bit field holds 32 distinct values whose minimum is 0, not 1.)

**Wire encoding for `chunk_set_id`:** the 20-bit value is packed into chars 2–5 in big-endian 5-bit-symbol order — bits 19..15 in char 2, 14..10 in char 3, 9..5 in char 4, 4..0 in char 5. Decoders reconstruct the value via `(char2 << 15) | (char3 << 10) | (char4 << 5) | char5`.

`chunk_set_id` is opaque to the format; its only purpose is mismatch detection during reassembly. Decoders MUST accept any 20-bit value.

**Encoders MUST reuse the same value for all re-encodings of the same card.** Re-encoding a card is not a new card, and a backup format whose output changes under a repeat encode cannot be compared against a reference implementation, SHA-pinned as a fixture, or re-derived years later from the same inputs.

The conforming stateless way to satisfy that is to derive the value from the payload. mk-codec takes the **top 20 bits of `SHA-256(canonical_bytecode)`, MSB-first** — the hash the chunk layer already computes for the cross-chunk integrity suffix:

```text
chunk_set_id = (h[0] << 12) | (h[1] << 4) | (h[2] >> 4)   where h = SHA-256(canonical_bytecode)
```

This mirrors the sibling format: md-codec's `derive_chunk_set_id` takes the top 20 bits of its payload hash by the same MSB-first rule.

Deriving from the *whole* payload distinguishes cards with **distinct payloads**. Two cards with one payload are the same card and have the same id: a key that stands in two places of a wallet has one card. No tool makes the id from anything else by default.

**Not a privacy mechanism.** A derived id is a deterministic function of the payload, so it exposes 20 bits of that payload's hash and makes two encodings of one card linkable. That costs nothing: an mk1 string is plaintext and its payload is fully recoverable by any reader. The derivation is for reproducibility.

An encoder MAY instead carry a value chosen some other way (mk-codec exposes `encode_with_chunk_set_id`, and `mk encode --chunk-set-id`), provided it still reuses that value across re-encodings of the same card. Any choice is interop-equivalent; the field is opaque.

> **History.** v0.1 originally said encoders SHOULD draw this from a CSPRNG "at first encoding" and reuse it thereafter. A stateless encoder has nowhere to keep "the value from first encoding", so `mk encode` drew fresh entropy per invocation and emitted a different card on the wire every run — measured 2026-08-14. See DECISIONS D-16.

Chunk-type byte assignments:

| Type byte | Variant | Use |
|---|---|---|
| `0x00` | `SingleString` | Payload + headers fit in one long-code string |
| `0x01` | `Chunked` | Default for typical mk1 cards |
| `0x02..0x1F` | reserved | Decoders MUST reject; range exhausts the 5-bit field |

The `type` field is exactly 5 bits wide; the reserved range `0x02..0x1F` covers all unallocated values without spillover space. Future format extensions cannot widen the field without bumping the version byte.

No additional types required (D-5 — one xpub per card, atomic).

### 2.6 Cross-chunk integrity hash

For chunked cards, the canonical bytecode (from §3) is followed by a 4-byte `cross_chunk_hash` before chunk-splitting:

```text
cross_chunk_hash = SHA-256(canonical_bytecode)[0..4]
```

The hash is appended to the canonical bytecode, and the resulting byte stream is split into chunk fragments. Decoders compute the hash over the reassembled bytecode (excluding the trailing 4 hash bytes) and verify it matches the trailing bytes. Mismatch MUST cause the decode to fail with an error specifically identifying the cross-chunk integrity check (`Error::CrossChunkHashMismatch`).

## §3. Bytecode Layer

### 3.1 Bytecode header

The first byte of the bytecode payload (after chunk-header reassembly) is the **mk1 bytecode header**:

```text
bits 7-3: version          (5 bits)  — 1, the number on the strings (§2.5)
bit 2:    fingerprint flag (1 bit)   — 1 if origin_fingerprint is present, 0 if omitted
bit 1:    tie flag         (1 bit)   — 1 if the card names wallets (§3.3), 0 if it names none
bit 0:    reserved         (1 bit)   — MUST be 0
```

| first byte | meaning |
|---|---|
| `0x08`, `0x0c` | untied, without / with fingerprint |
| `0x0a`, `0x0e` | tied, without / with fingerprint |

Other values MUST be rejected. A card of version 0 is refused by its number; it is never read as tied or as untied. The version is no fault of the plate: it was made by an `mk` before 0.24.0, and `mk` 0.23.0 reads it and says whether the card is whole. `mk` says so beside the refusal, never that the card is good (it has not put the strings together), on a line of its own, because the refusal's sentence is the same in every tool.

### 3.2 Payload field order

After the bytecode header, the payload encodes the following fields in order (per closure Q-6):

```text
[bytecode_header   : 1 B]
[tie_count         : 1 B; 1..=255]   ← present iff bytecode_header bit 1 set
[wallet_ties       : 4 × N B; strictly ascending]   ← present iff bytecode_header bit 1 set
[origin_fingerprint: 4 B]   ← present iff bytecode_header bit 2 set
[origin_path       : 1 B (std-table indicator, or a one-byte short path; see §3.5 Case C) OR 2..=6 B (indicator + account number; see §3.5 Case D) OR 2..=52 B (explicit: 0xFE + count + 0..=10 LEB128 components, ≤5 B each; count 0 = no-path / depth-0 key; see §3.5)]
[xpub_compact      : 73 B]
```

Total bytes for a mainnet card with one tie, std-table indicator and fingerprint: `1 + 1 + 4 + 4 + 1 + 73 = 84 B`. The same card without a tie: `1 + 4 + 1 + 73 = 79 B`.

**Rationale for ordering** (closure-locked):

- Ties first → a recovery tool can sort many cards by the wallets they name before parsing the rest.
- Origin fingerprint + path next → matches BIP 380 origin notation `[fp/path]` reading order.
- Xpub last → fixed-size, end-of-payload, simplest streaming-parser shape; also positions the largest field at a known offset.

### 3.3 Wallet ties

A **wallet tie** is a 4-byte name of a wallet. A card MAY carry one for each wallet that its key serves.

**The card.** Header bit 1 set: a count byte (1 to 255) and that many ties follow. Header bit 1 clear: neither is there. The bit alone decides; a reader MUST NOT infer "untied" from a value, and the tie `00000000` has no special meaning. Ties stand in strictly ascending byte order: the encoder sorts them and drops a repeated one, and a decoder MUST refuse any other order.

**The value.**

```text
tie = SHA-256( "mk1 wallet tie" || a || len(S1) || S1 || ... || len(Sa) || Sa || n || K1 || ... || Kn )[0..4]
```

- `"mk1 wallet tie"` is 14 ASCII bytes. `a`, each `len` and `n` are one byte each.
- `S1` to `Sa`: one scriptPubKey for each alternative of the multipath, in written order (`<0;1>`: receive, then change). `a` is 1 without a multipath. A key that has no multipath of its own is the same in every alternative.
- In `S`, every key is taken at index 0, but the keys of a `sortedmulti` or `sortedmulti_a` at index 1, in the ascending order that they have there. If all keys of such a multisig are one and the same derived key in an alternative (the same chain code and public key, after that alternative's step of the multipath), they are taken at index 0 too in that alternative.
- `K`: the 65 bytes `chain code || public key` of every key in an `@N` place, each different one once, in ascending byte order. A key whose public key is the NUMS point (`0250929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0`) is not among them, whatever its chain code and its place. An unspendable internal key that md1 holds as a mark has no `@N` place and is not among them either. In `S` each of these keys stands as in every address (Liana's at index 0).

**The property it must have:** two policies give the same bytes to the hash exactly when they are one wallet: the same number of alternatives, and in each the same scriptPubKey at every index. So one wallet has one tie however its policy is written, and it does not depend on fingerprints, on written key paths, on the network name, or on whether the md1 on the plate holds keys. The two indexes carry this: only the order inside a sorted multisig changes from index to index. The property holds for every policy an md1 can hold (at most one multipath step after the key, then `*`); if md1 ever takes a longer path there, the rule must be proved again.

**A tie needs every key of the wallet.** Without them there is no tied card, and no tool writes a template's id in its place. A wallet whose first address cannot be worked out from public keys has no tie. The one implementation is md-codec's `compute_wallet_tie`; tools SHOULD call it rather than write a second one.

**The tie leaves out the network and the key paths on purpose:** the same keys in the same scripts are the same wallet on every network, a path is no part of a script, and both stand in the card's own fields, so a tie that agrees says nothing about them.

**What it shows.** It is a name, not a proof. A chance match is 1 in 4 thousand million. It shows a mix-up, not a forgery: a person who has the other public keys can make a card with any tie, and can search for a key that gives a wanted one (about 2^32 tries). With the keys in the hash, a finder of one multisig card cannot search the block chain for its wallet by the tie.

### 3.4 Origin fingerprint

The 4-byte BIP 32 master fingerprint, identifying the seed from which this xpub was derived. Verbatim from the BIP 380 origin-notation `[fp/...]` prefix.

**Present only if bytecode-header bit 2 is set; otherwise omitted from the payload entirely** (closure Q-8).

The value `00000000` means **not known**: some wallet software writes it for a key whose master it has not seen. It names no master, so a match on it says nothing. A card may carry it at a path of two steps or more; a reader SHOULD warn that the fingerprint is not known (at depth 0 and 1, §4 rule 15 decides). An encoder that does not know the fingerprint SHOULD leave the field out.

A reader SHOULD also warn when the network of the key and the coin type of the path disagree (an `xpub` at `1'`, a `tpub` at `0'`). The card itself is valid.

### 3.5 Origin path encoding

The first byte of the path is an indicator. It selects one of four cases: a path of the mk1-internal standard table (Case A), an explicit path after `0xFE` (Case B), a default path in one byte (Case C), or a known path with an account number (Case D). Cases C and D together are **the short form**:

> **Path dictionary divergence note (v0.2.2).** Earlier mk-codec releases (≤ v0.2.1) described this dictionary as mirroring md1's `Tag::SharedPath` table byte-for-byte. md-codec v0.10.0 carried a compatible `Tag::OriginPaths` table at the same byte-for-byte tip, then md-codec v0.11 dropped path dictionaries from md1 entirely as part of the v0.11 wire-format cleanup (per [`descriptor-mnemonic/design/SPEC_v0_11_wire_format.md` §1.4](https://github.com/bg002h/descriptor-mnemonic/blob/main/design/SPEC_v0_11_wire_format.md)). As of mk-codec v0.2.2, mk1's standard-table dictionary is **standalone** — it is mk1-internal and no longer a sibling mirror of an md1 table. The 14-entry table below is the canonical mk1 source of truth; future entries are an mk1-side decision and have no md1 counterpart.

**Case A — standard-table indicator** (1 byte total):

| Indicator | Path |
|---|---|
| `0x01` | `m/44'/0'/0'` (BIP 44 mainnet) |
| `0x02` | `m/49'/0'/0'` (BIP 49 mainnet) |
| `0x03` | `m/84'/0'/0'` (BIP 84 mainnet) |
| `0x04` | `m/86'/0'/0'` (BIP 86 mainnet) |
| `0x05` | `m/48'/0'/0'/2'` (BIP 48 segwit-v0 multisig mainnet) |
| `0x06` | `m/48'/0'/0'/1'` (BIP 48 nested-segwit multisig mainnet) |
| `0x07` | `m/87'/0'/0'` (BIP 87 multisig mainnet) |
| `0x11`–`0x17` | Testnet variants — full 7-entry coverage as of v0.2.0 |

(The 14-entry table is mk1-internal as of mk-codec v0.2.2; see the divergence note at the start of §3.5.)

**Note on `0x16` (history).** mk1 v0.1.x reserved `0x16`, awaiting alignment with md1's then-corresponding dictionary entry. md-codec v0.9.0 (and v0.10.x) carried a compatible table; mk-codec v0.2.0 added `(0x16, "m/48'/1'/0'/1'")` to `STANDARD_PATHS` at that time. The change is wire-additive: v0.1.x decoders reject `0x16` with `Error::InvalidPathIndicator(0x16)`; v0.2+ decoders accept and resolve to the BIP 48 testnet nested-segwit path. md-codec v0.11+ has since dropped path dictionaries entirely; the historical mirror invariant is retired (see the divergence note above and `design/FOLLOWUPS.md::path-dictionary-mirror-stewardship`).

**Case B — explicit-path escape hatch**, marked by indicator `0xFE`:

```text
[0xFE]
[component_count: 1 byte; MUST be in 0..=10 (0 = no-path / depth-0 root key)]
[component_1 ... component_N: each LEB128-encoded u32]
```

Each component encodes a u32 BIP 32 child number (hardened bit set in the high bit per BIP 32 convention; the LEB128 carries the full 32 bits including hardened-marker).

Encoders MUST reject a component whose BIP 32 index (the 31-bit value, without the hardened marker) is 2³¹ or more, in either the normal or the hardened form, with `Error::InvalidPathComponent` (`component <n> index <i> is out of the BIP 32 range 0..2^31`, n counted from 1). Such a value cannot be written as one u32 without colliding with the hardened marker: a normal index 2³¹+1 would be written as the hardened component 1' and decode as a different path (mk-codec 0.6.0+).

A path of the standard table has one form on the wire. A path that has a short form (Case C, else Case D) has two, the explicit form and the short form; decoders MUST accept both, and a program that writes the content of a card again MUST keep its form, because the chunk set id is a hash of the content. Every other path has one form. Encoders MUST emit each component in minimal LEB128 (the last byte is not `0x00` unless it is the only byte), and MUST write a path of the standard table by its indicator, never with `0xFE`. Decoders MUST refuse every other form (§4 rule 6).

**Component-byte sizing.** LEB128 of a u32 takes 1–5 bytes depending on the encoded value: any u32 with bit 28 or higher set (which includes every hardened component, since the hardened-marker is bit 31) requires the full 5 bytes; non-hardened components < 2²⁸ take 1–4 bytes. The closure design's and implementation plan's worst-case bound `1 + 1 + 5N B` is the upper limit for an N-component explicit path; for typical BIP-style paths (which are mostly hardened), this bound is also the typical case. Concretely: `m/48'/0'/0'/2'` (4 components, all hardened) explicit-encodes to `1 + 1 + 4×5 = 22 bytes` — though such a path would normally use the 1-byte standard-table indicator `0x05` instead. The `5N` shorthand in §3.2 below uses this worst-case bound.

**Path-component cap = 10** (closure Q-3). BIP 32 itself allows depth ≤ 255; real wallets use ≤ 6. The 10-component cap bounds chunk-size attacks without rejecting any plausibly real path; tighter caps don't lock out real users while bounding worst-case malicious-path inflation more aggressively. Decoders MUST reject `component_count > 10` with `Error::PathTooDeep`. `component_count == 0` is **valid** as of v0.4.0 and denotes a key with no derivation path (`depth 0` — e.g. a raw WIF / master key); see §3.6. Earlier decoders reject it as `PathTooDeep(0)`, so the addition is wire-additive (like `0x16`).

**Case C — one byte for a default path**

The byte names the whole path. There are 70 such bytes and no others:

| mainnet | testnet | path (`c` is 0 or 1) | who uses it |
|---|---|---|---|
| `0x08` | `0x18` | `m/48'/c'/0'/3'` | taproot multisig by custom: BIP 48 names only `1'` and `2'` |
| `0x0a` | `0x1a` | `m/270028'/c'/0'/0'` | `ms derive`, template `bg002h-tr`, account 0 |
| `0x0b` | `0x1b` | `m/270028'/c'/0'/1'` | `ms derive`, template `bg002h-wsh`, account 0 |
| `0x40` + seat | `0x60` + seat | `m/270028'/c'/seat'`, seat 0 to 31 | the Refugium seats of key round 0 |

**Case D — indicator and account number**

The indicator names the path and the account number `A` follows it. There are 22 such indicators and no others:

| mainnet | testnet | path | who uses it |
|---|---|---|---|
| `0x21` | `0x31` | `m/44'/c'/A'` | BIP 44 |
| `0x22` | `0x32` | `m/49'/c'/A'` | BIP 49 |
| `0x23` | `0x33` | `m/84'/c'/A'` | BIP 84 |
| `0x24` | `0x34` | `m/86'/c'/A'` | BIP 86 |
| `0x25` | `0x35` | `m/48'/c'/A'/2'` | BIP 48, segwit |
| `0x26` | `0x36` | `m/48'/c'/A'/1'` | BIP 48, nested segwit |
| `0x27` | `0x37` | `m/87'/c'/A'` | BIP 87 |
| `0x28` | `0x38` | `m/48'/c'/A'/3'` | taproot multisig |
| `0x29` | `0x39` | `m/270028'/c'/A'` | a Refugium seat of round 1 or later; `A` is `32 x round + seat` |
| `0x2a` | `0x3a` | `m/270028'/c'/A'/0'` | `ms derive`, template `bg002h-tr` |
| `0x2b` | `0x3b` | `m/270028'/c'/A'/1'` | `ms derive`, template `bg002h-wsh` |

Except for the Refugium seats, the second hex digit is the same for one kind of path in all three tables: `0x05` and `0x25` are both BIP 48 segwit, `0x08` and `0x28` both taproot.

The account number is written as LEB128, without the hardening bit, in as few bytes as it needs: 1 byte for 0 to 127, 2 for 128 to 16,383, 3 to 2,097,151, 4 to 268,435,455, 5 to 2,147,483,647. The indicator says that the step is hardened.

A path that has a one-byte form, in the standard table or in Case C, MUST NOT be written in Case D, and decoders MUST refuse it there (`Error::InvalidPathComponent`): `23 00` is `m/84'/0'/0'`, which is `0x03`, and `28 00` is `m/48'/0'/0'/3'`, which is `0x08`.

Indicators `0x00`, `0x09`, `0x0c` to `0x10`, `0x19`, `0x1c` to `0x20`, `0x2c` to `0x30`, `0x3c` to `0x3f`, `0x80` to `0xfd` and `0xff` are **reserved** and MUST NOT be emitted by encoders. Decoders MUST reject reserved indicator bytes with `Error::InvalidPathIndicator`.

### 3.6 xpub encoding (compact-73)

mk1 encodes xpubs in a **73-byte compact form** (closure Q-7):

```text
[xpub.version          : 4 B]   — network-specific (mainnet xpub = 0x0488B21E)
[xpub.parent_fingerprint: 4 B]
[xpub.chain_code       : 32 B]
[xpub.public_key       : 33 B] — compressed secp256k1
                         ────
                         73 B
```

The fields `xpub.depth` and `xpub.child_number` are absent from the wire and reconstructed at decode time from `origin_path`:

```
depth        := component_count(origin_path)              (0 for the no-path case)
child_number := last_component(origin_path) including hardened-bit encoding,
                or Normal{0} when origin_path is empty (depth-0 / no-path key)
```

For a standard-table indicator or a one-byte short path, both come from the table entry. For an indicator with an account number, both come from the path that the two give. For the explicit-path escape hatch, both come from the on-wire components. For the no-path case (explicit `count == 0`), `depth = 0` and `child_number = Normal{0}` (the BIP 32 master convention).

**Why compact-73:** the dropped fields (`depth`, `child_number`) are redundant with `origin_path`; carrying them on-wire risks the drift detected by md1-style drift-rule logic. Compact-73 is *lossless because the encoder enforces agreement*: both fields are reconstructible from the path, AND `encode` rejects any `xpub` whose `depth` / `child_number` disagree with `origin_path` (`Error::XpubOriginPathMismatch`), saving 5 bytes per card (~one row of typical hand-engraving). The agreement check treats an empty `origin_path` as expecting `child_number = Normal{0}`, so a consistent depth-0 / no-path card encodes while a depth-0 card with a non-`Normal{0}` child is rejected. The drift class is closed on the emit side by that encoder invariant (§4).

**Limit-of-detection note (carries into §6 normative recommendations):** (As of mk-codec 0.3.2 the **emit** side of this hazard is closed: `encode` rejects a depth/child-mismatched card outright — see §4's encoder-side invariant — so the codec can no longer *produce* such a card. The residual limit-of-detection below applies only to hand-constructed bytecode fed directly to the decoder, which reconstructs from the path with no on-wire depth to cross-check.) Under compact-73, an operator who picks the wrong standard-table indicator while engraving the right xpub bytes produces a card that decodes without error and reconstructs an xpub claiming the wrong derivation path. The card's chain_code and public_key are correct (addresses derive correctly), but the path embedded in the reconstructed BIP 32 serialization is wrong. Detection of this class of error happens at the §5 step 5 Wallet Instance ID check — only when the user has an externally-anchored expected wallet identity to compare against. Single-wallet recoveries without an external anchor will reconstruct the wrong-path xpub silently. §6 recommends an out-of-band first-address verification before moving funds.

### 3.7 Bytecode header reserved bits

The reserved bit of the bytecode header (bit 0) MUST be 0. Decoders MUST reject it set with `Error::ReservedBitsSet`. It is kept for a later form of the xpub without network and parent fingerprint; any other use takes version 2.

(Bit 2 was originally reserved; closure Q-8 allocated it as the fingerprint flag. Version 1 allocated bit 1 as the tie flag and gave bit 3 to the version.)

## §4. Bytecode-Validity Rules

A decoder MUST reject mk1 bytecode that:

1. Has a bytecode header with version ≠ 1 (`Error::UnsupportedVersion`).
2. Has the reserved bit set (`Error::ReservedBitsSet`).
3. Has the tie flag set and `tie_count == 0` (`Error::WalletTieCountZero`), or ties that are not strictly ascending (`Error::WalletTiesNotAscending`).
4. Has an origin path indicator outside the defined tables (`Error::InvalidPathIndicator`).
5. Has an explicit path with `component_count > 10` (`Error::PathTooDeep`). `component_count == 0` is **valid** as of v0.4.0 (no-path / depth-0 key; see §3.6).
6. Has a path component that overflows a u32 or is not in minimal LEB128, or an explicit (`0xFE`) path that the standard table names, or a path with an account number that has a one-byte indicator, or an account number of 2^31 or more (`Error::InvalidPathComponent`).
7. Has xpub version bytes that don't match a known network's xpub prefix (`Error::InvalidXpubVersion`).
8. Has xpub `public_key` bytes that do not parse as a valid compressed secp256k1 point (`Error::InvalidXpubPublicKey`). Realistically unreachable for inputs that pass BCH verification, but required for hand-constructed inputs fed directly to the bytecode decoder.
9. Truncates anywhere mid-field (`Error::UnexpectedEnd`).
10. Has trailing bytes after the xpub (`Error::TrailingBytes`).

Encoder-side invariant (not a decoder rule): encoders MUST set the bytecode-header fingerprint flag (bit 2) if and only if `origin_fingerprint` is present in the payload. The invariant is structurally undetectable at decode time (no length prefix distinguishes "flag set, fp present" from "flag unset, fp omitted"); a decoder follows the flag verbatim. A hand-crafted bytecode that violates the invariant decodes to a wrong-but-internally-consistent `KeyCard`; detection happens at the higher Wallet Instance ID check (§5 step 5).

Encoder-side invariant (not a decoder rule): encoders MUST reject a card whose `xpub.depth ≠ component_count(origin_path)` OR whose `xpub.child_number ≠ [last_component(origin_path), or Normal{0} when origin_path is empty]`, with `Error::XpubOriginPathMismatch`. A consistent depth-0 / no-path card (`depth 0`, empty path, child `Normal{0}` — e.g. a raw WIF) is **valid** and encodes; the invariant rejects only genuine disagreement. Compact-73 drops `depth`/`child_number` and the decoder reconstructs them from `origin_path`, so a mismatched card would decode to a different-metadata xpub (chain_code/public_key — and therefore addresses — are unaffected). Like the fingerprint-flag invariant, this is structurally undetectable at decode (no on-wire depth to compare); a hand-crafted bytecode violating it decodes to a wrong-but-internally-consistent `KeyCard`, detectable only at the higher Wallet Instance ID check (§5 step 5).

Key rules (rule 15 below; encoders and decoders alike): for a depth-0 card (empty `origin_path`), both MUST reject an `xpub.parent_fingerprint` other than `00000000` (BIP 32 serializes a master key with a zero parent fingerprint) with `Error::MasterParentFingerprintNonzero`. When `origin_fingerprint` is present, both MUST also reject one that differs from the key's own fingerprint (the first 4 bytes of HASH160 of `xpub.public_key`) with `Error::MasterFingerprintMismatch`. The second rule has one exception: a key with an all-zero chain code (the depth-0 form a toolkit builds from a raw WIF, which has no master) may carry origin fingerprint `00000000`. The first rule has none. For a depth-1 card (one `origin_path` component), when `origin_fingerprint` is present, both MUST reject one that differs from `xpub.parent_fingerprint` with `Error::OriginParentFingerprintMismatch` (the parent of a depth-1 key is the master); this rule has no exception. Unlike the invariants above, these three are detectable at decode. No encoder of version 1 ever wrote such a card, so every verb of `mk` refuses it with the error (exit 2) and prints nothing of it. `KeyCard::validate` returns the same error for a card built in memory.

Additional decoder rules at the string/chunking layer:

11. For chunked input: chunks share a common `chunk_set_id`; mismatched `chunk_set_id` MUST be rejected (`Error::ChunkSetIdMismatch`).
12. For chunked input: `chunk_index` values cover `0..total_chunks` exactly once; gaps, duplicates, or out-of-range values MUST be rejected (`Error::ChunkedHeaderMalformed`).
13. For chunked input: reassembled bytecode's trailing `cross_chunk_hash` MUST equal `SHA-256(canonical_bytecode)[0..4]` (`Error::CrossChunkHashMismatch`).
14. The 5-bit payload symbols, after BCH verification, MUST byte-align: fewer than 5 pad bits are left over, and they are zero. Non-zero pad bits, or a whole symbol that is not needed, MUST be rejected with `Error::MalformedPayloadPadding` (parallels md1's analog).
15. A card that breaks a key rule at depth 0 or 1 (the key rules above) MUST be rejected with `Error::MasterParentFingerprintNonzero`, `Error::MasterFingerprintMismatch` or `Error::OriginParentFingerprintMismatch`. (This is a rule of the bytecode layer; it stands here so that the numbers above stay.)
16. For chunked input: any division of the stream into strings is read, whichever encoder made it, but every string carries at least one byte of it. A string with an empty fragment MUST be rejected with `Error::ChunkedHeaderMalformed`.

Note: the v0 spec sketch's `XpubDepthMismatch` rule is re-instated under compact-73 as an **encoder-side invariant** `Error::XpubOriginPathMismatch`, covering BOTH `depth ≠ component_count(origin_path)` and `child_number ≠ last_component(origin_path)` — where an empty `origin_path` (the no-path / depth-0 case) expects `child_number = Normal{0}` rather than a terminal component (the original sketch was depth-only). It is enforced at encode (see the encoder-side invariant paragraph above); the decoder cannot detect it because `depth`/`child_number` are not carried on-wire.

## §5. Linkage to MD

A tied key card declares: "this xpub is a key of each wallet named here" (§3.3). An untied card declares nothing about wallets.

**Recovery flow:**

1. Decode the policy card and the key cards.
2. Plug the xpub of each key card into its `@N` slot in the policy template (matched by origin path or by user assignment).
3. When every `@N` has its key, compute the tie `T` of the wallet that all keys make together.
4. Compare `T` with the ties on the key cards. The verdict is on the wallet, never on one card alone:
   - at least one card names `T`: the keys belong together, and that one card vouches for every key. A card that names only other wallets gets a warning;
   - no card names `T`, and at least one is tied: refuse the assembly;
   - no card is tied: not known. Go on with a warning, and do not say that the cards were checked.

   While a key is missing, `T` is not known: say so and do not guess.
5. Compute the **Wallet Instance ID** for the assembled wallet: the WalletPolicyId of the assembled descriptor, `md_codec::compute_wallet_policy_id(&assembled)` (md SPEC v0.13 §5.3). With concrete xpubs in its `@N` slots the identity's preimage covers them, so this one value is the per-instance check; there is no separate instance hash (md BIP §"Policy identifier"). The preimage takes the 65 bytes chain code || compressed public key of each xpub, without its parent fingerprint, not its 78-byte BIP 32 serialization.

   The value is presence-significant on fingerprints as well as xpubs. An `@N`'s origin fingerprint in the assembled descriptor is its key card's `origin_fingerprint` or the policy card's fingerprint for that `@N`; if both cards carry one and they differ, reject the assembly. An `@N` that neither card gives one has none (a privacy-preserving key card carries none). Compare against the wallet identity the user expected to recover (e.g., a separately-anchored WalletPolicyId, its 12-word phrase from `WalletPolicyId::to_phrase`, or a digital backup record). Reject on mismatch, with one exception: when some `@N` has no fingerprint, the expected identity may have been computed with one, so first take those fingerprints from another record of the same wallet (its descriptor backup, or the master fingerprint of that cosigner's seed) and recompute. If no record supplies them, step 5 cannot confirm the wallet: say so, and verify the first address derived from the assembled descriptor against an independently-recorded expected address (§6) before any funds move. Fingerprints do not change addresses.
6. Accept and proceed to address derivation.

Step 4 finds a mix-up of cards. Step 5 is the cryptographic per-instance check. Both are required for safe recovery.

**Implementation note:** step 3 is md-codec's `compute_wallet_tie` and step 5 its `compute_wallet_policy_id`, both applied to the assembled descriptor. mk1 implementations SHOULD call them directly rather than reimplementing the preimages.

### 5.1 Authority precedence (mk1 ↔ md1 path information)

When both an mk1 card and an md1 card with per-`@N` paths participate in recovery for the same wallet, mk1's `origin_path` is **authoritative** for the xpub's derivation. md1's per-`@N` path is the policy's **expected** path (descriptive, sanity-check role).

Mismatch MUST cause **the recovery orchestrator** to reject the assembly. Per-format decoders are not required to be aware of cross-format context; the cross-format consistency check belongs to the orchestrator layer that sits above both decoders.

Implementations MUST surface a precise error identifying both the policy-side expected path and the key-side actual path so the user can diagnose which card's path information is wrong.

(For the md1 side see md1's BIP §"Per-`@N` path declaration".)

## §6. Privacy

**An mk1 card alone is a strictly larger privacy footprint than the corresponding md1 policy card.**

A lost or photographed mk1 card reveals:

- The xpub → full transaction history (every receive/change address) for that account is reconstructable by anyone with the bitcoin chain.
- The origin fingerprint (when present) → identifies the master seed (4-byte fingerprint is weak but sufficient as a hint). Optional per closure Q-8.
- The origin path → identifies the BIP-style account family.
- The wallet ties (when present) → name the wallets this xpub serves, to a reader who has their keys; several ties show that the key is in several wallets.

By contrast, an md1 policy card alone reveals only the **policy structure** (template) and optionally fingerprints (with stderr warning); it does not enable transaction-history reconstruction.

**Recommendations** (informational, not normative):

- Engrave mk1 cards on durable physical media but store with the same physical security as a seed backup. Safety-deposit boxes, fire safes, etc.
- Never photograph mk1 cards. The xpub's full transaction history is one OCR away.
- Cosigners who participate in multiple wallets have a privacy choice in the ties: a card that names several wallets reveals to whoever recovers one of them that the cosigner is in several. Cosigners who care about cross-wallet privacy should name one wallet per card and engrave additional cards, or name none.
- **Optional fingerprint engraving (closure Q-8).** Cosigners who do not need their mk1 card to carry master-seed identification (e.g., when the policy card already carries fingerprints, or when `@N` assignment is performed out-of-band) MAY engrave with the fingerprint flag unset, omitting `origin_fingerprint`. Encoders SHOULD expose this as an explicit choice rather than a default. The reference CLI makes it required: a single-card `mk encode` that passes neither `--origin-fingerprint` nor `--privacy-preserving` is refused with exit 64.
- **Disposal of rotated cards.** When an xpub is rotated to a new master seed, the corresponding mk1 card SHOULD be physically destroyed. Engraved-on-steel cards that are no longer cryptographically active still carry the same privacy footprint as active cards (full transaction history reconstructable).
- **Hand-off discipline.** An mk1 card transferred to a wallet creator at provisioning time carries the same per-card privacy footprint as one read at recovery time. Cosigners SHOULD treat the act of hand-off — including any photograph, scan, or transcription that occurs during it — with the same operational discipline as they would the card itself in long-term storage.
- **Integrity detection limit (closure Q-7 → §6 normative).** Under the locked compact-73 xpub form, an operator who selects the wrong standard-table path indicator while engraving the correct xpub bytes produces a card that decodes without error but reconstructs an xpub claiming the wrong derivation path. Detection of this class of error happens at the Wallet Instance ID check (§5 step 5), which requires the user to hold an externally-anchored expected wallet identity. Cosigners performing single-wallet recoveries without an external anchor SHOULD verify the first address derived from the reconstructed xpub against an independently-recorded expected address before proceeding with funds movement.

## §7. Family-stable generator string

Locked per closure Q-10: `mk-codec X.Y` where `X.Y` is the major.minor version of the reference implementation's published crate. Mirrors `md-codec`'s convention.

Vector files use this token for family-stable SHA-256 anchoring. Patch-version bumps don't roll the token.

## §8. Out-of-scope items deferred

| Item | Rationale | Future version |
|---|---|---|
| xprv (extended private key) | Secret material is BIP 93's job; out of scope here | (no plan) |
| MuSig2 aggregate keys | Different primitive; needs its own design | mk v0.X |
| Compact-65 xpub (drop version + parent_fingerprint) | Lossy; parent_fingerprint loss not justified at the present threat model. Header bit 0 is kept for it. | later |
| Xpub network override | Network is implied by the policy card today; cross-network use cases not yet driving | mk v0.X |

## §9. Closures (2026-04-29)

All ten v0.1 open questions Q-1..Q-10 are closed. See [`docs/superpowers/specs/2026-04-29-mk1-open-questions-closure-design.md`](../docs/superpowers/specs/2026-04-29-mk1-open-questions-closure-design.md) for fresh-eyes rationale and the locks.

| ID | Locked answer | Section |
|---|---|---|
| Q-1 | Domain `b"shibbolethnumskey"`; constants 0x1062435f91072fa5c (regular), 0x41890d7e441cbe97273 (long) | §2.3 |
| Q-2 | 4-byte Policy ID stub (version 0). **Replaced in version 1** by the optional 4-byte wallet tie | §3.3 |
| Q-3 | Path-component cap = 10 | §3.5 |
| Q-4 | mk1 declares authority precedence; md1 carries its own per-`@N` paths (md1 BIP §"Per-`@N` path declaration") | §5.1 |
| Q-5 | Chunk types 0x00=SingleString, 0x01=Chunked; full string-layer header structure pinned | §2.5 |
| Q-6 | Payload field order: header → ties → fp → path → xpub_compact | §3.2 |
| Q-7 | Compact-73 xpub form (drop redundant depth + child_number) | §3.6 |
| Q-8 | Bytecode header bit 2 = optional fingerprint flag | §3.1 + §6 |
| Q-9 | Split trigger: both formats v1.0 with cross-validated conformance vectors | (DECISIONS.md / FOLLOWUPS) |
| Q-10 | Family token `mk-codec X.Y` | §7 |

Pre-BIP-submission audit items (NUMS structural-relationship audit, HRP `mk` collision check, BIP cross-reference completeness, decoder Error-variant ↔ negative-vector parity) tracked in `FOLLOWUPS.md` at tier `pre-bip-submission`.

## §10. Reference implementation

`crates/mk-codec/` — reference implementation. v0.1 forks BCH primitives from `md-codec` per D-13. Eventual extraction to a shared `mc-codex32` crate (likely a third sibling repo per D-12) is committed but deferred per closure Q-9 (trigger: both md-codec and mk-codec at v1.0 with cross-validated conformance vectors).

## §11. BIP draft

`bip/bip-mnemonic-key.mediawiki` — BIP draft. Mirrors the structure of `bip/bip-mnemonic-descriptor.mediawiki` adapted for mk1's narrower scope. Pre-submission audit items must clear before formal BIP submission per D-11.

---

## Appendix A — provenance

This v0.1 spec was originally written 2026-04-29 as a follow-on artifact to `DECISIONS.md`. The Q-1..Q-10 closures landed the same day via a re-litigate-from-scratch design pass with the project author; the closure design is at `docs/superpowers/specs/2026-04-29-mk1-open-questions-closure-design.md` and was reviewed by an opus reviewer (8 should-address fixes applied inline before commit). The implementation plan is at [`IMPLEMENTATION_PLAN_mk_v0_1.md`](./IMPLEMENTATION_PLAN_mk_v0_1.md); per-phase opus reviews are persisted to `design/agent-reports/`.
