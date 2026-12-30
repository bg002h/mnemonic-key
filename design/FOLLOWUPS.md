# mk1 follow-up tracker

Single source of truth for items surfaced during a review or implementation pass that were not fixed in the same commit. Mirrors the convention in the `descriptor-mnemonic` (md1) repo.

## How to use this file

**Format for each entry:**

```markdown
### `audit-2026-06-10-backlog` — verified findings from the first independent Fable constellation audit

- **Surfaced:** 2026-06-10, the 23-agent read-only architecture audit (find → adversarial-verify → synthesize). 48 verified findings constellation-wide (0 critical); this repo's share below. **Full report + per-finding detail (claim/evidence/fix/disposition):** `../../mnemonic-toolkit/design/agent-reports/constellation-architecture-audit-2026-06-10.md` (committed in the toolkit repo). Promote any line to its own `### <id>` entry when worked; resolve here as fixed.
- **This repo's verified findings (4):**
  - **[IMPORTANT] ✓ RESOLVED (mk-cli v0.8.0, 2026-06-10)** `from-md1-test-tautology` — promoted to its own entry below; de-tautologized to a frozen literal golden.
  - **[IMPORTANT] ✓ RESOLVED (mk-cli v0.8.0, 2026-06-10)** `stub-formula-divergence` — promoted to its own entry below; mk-cli aligned to the toolkit's `WalletPolicyId` stub formula.
  - **[obs]** `noncanonical-path-encoding-accepted` — A standard-table path (e.g. m/44'/0'/0') can be decoded either from its 1-byte table indicator or from an explicit 0xFE+count+LEB128 encoding; decode_path accepts both and yields the same DerivationPa (`crates/mk-codec/src/bytecode/path.rs:101-132 (decode_path / decode_explicit_path) vs :85-98 (encode_path)`)
  - **[obs]** `total-chunks-underflow-internal` — `let total_chunks_wire = (total_chunks - 1) & 0x1F;` underflows if total_chunks == 0 (panic in debug, wrap to 255 then &0x1F=31 in release). The only production constructor of Chunked headers is split (`crates/mk-codec/src/string_layer/header.rs:88 (in to_5bit_symbols); sole production constructor crates/mk-codec/src/string_layer/chunk.rs:73`)
- **Status:** open (backlog index; individual items dispositioned in the report). 2 of 4 resolved (`stub-formula-divergence` + `from-md1-test-tautology`, mk-cli v0.8.0); the two `[obs]` items remain.
- **Tier:** audit-backlog.

### `stub-formula-divergence` + `from-md1-test-tautology` — mk1 policy_id_stub aligned to WalletPolicyId (audit I1+I2) (RESOLVED mk-cli v0.8.0)

- **Surfaced:** 2026-06-10 audit (above). **Resolved:** 2026-06-10, mk-cli v0.8.0 (MINOR). Plan + reviews: `design/PLAN_stub_formula_walletpolicyid.md`, `design/agent-reports/stub-formula-divergence-architect-consult.md`, `stub-formula-plan-r0-round{1,2}-review.md`.
- **What:** `derive_stub_from_md1` (`crates/mk-cli/src/cmd/mod.rs`) computed the 4-byte stub as `SHA-256(md_codec::encode_payload(descriptor))[..4]` — the md1 **bytecode** hash (`Md1EncodingId[..4]`, encoding-*sensitive*). The toolkit (`synthesize.rs`, 6 sites) computes `compute_wallet_policy_id(descriptor).as_bytes()[..4]` — the md v0.13 §5.3 **WalletPolicyId** (canonical-*expanded*, encoding-*stable*). Two formulas → a stub minted by `mk --from-md1` did not match a toolkit-emitted card and would not survive a re-encode of the same logical wallet. The companion test `from_md1_derivation` was tautological (recomputed the impl's own bytecode chain, so it could never catch the divergence).
- **CORRECTED rationale (recon overturned the audit's stated cause):** the audit implied "mk SPEC says use WalletPolicyId, mk-cli violates it." The opposite is true on the page — mk SPEC §3.3/§5 + closure Q-2 (locked 2026-04-29) **mandated the bytecode hash**, and mk-cli conformed. The real cause is that the mk SPEC is **stale**: `compute_wallet_policy_id` shipped in md-codec v0.13 (`d8ceb90`) *after* the Q-2 closure, so the SPEC could only cite the one md identity primitive that existed then. WalletPolicyId is canonical because a card-linking stub MUST be stable under re-encoding (pinned by md-codec `walletpolicyid_stable_across_origin_elision`/`_use_site_elision`), which the bytecode hash fails by construction — not because any spec said so. The toolkit was already correct and changed nothing.
- **Fix:** SPEC §3.3 (:186), §5 step 1 (:312), §9 Q-2 (:385) rewritten to WalletPolicyId (Q-2 annotated *superseded*, closure history preserved); BIP draft `bip/bip-mnemonic-key.mediawiki` rewritten in lockstep (glossary, naming-note section, Policy ID stubs, recovery flow); `derive_stub_from_md1` → `compute_wallet_policy_id` (2 callers unchanged); 4 phantom `§3.5.1` doc-cites repointed → §3.3; `from_md1_derivation` flipped to a frozen `EXPECTED_STUB = [0x3d,0x19,0x0a,0xf3]` literal (computed once out-of-band; test body must NOT call `compute_wallet_policy_id`). **Severity LOW:** unreachable from the shipped bundle path (toolkit mints via `KeyCard::new` + `self_check_bundle` both using the WalletPolicyId formula); bites only a user manually running `mk verify/encode --from-md1` against a toolkit md1. **No md-codec pin bump** (`compute_wallet_policy_id` present + byte-stable at the pinned `md-codec-v0.34.0`). **No `mk-codec` / cross-repo code lockstep** — internal to mnemonic-key. Toolkit cross-repo note filed (toolkit already correct).
- **Tier:** resolved.

### `<short-id>` — <one-line title>

- **Surfaced:** <Phase X.Y review of commit SHA>, or <inline TODO at file:line>, or <design discussion 2026-MM-DD>
- **Where:** <file:line> or <design — section name>
- **What:** 1–3 sentences describing the gap or improvement
- **Why deferred:** the reason it didn't ship in the original commit
- **Status:** `open` | `resolved <COMMIT>` | `wont-fix — <one-line reason>`
- **Tier:** `v0.1-blocker` | `v0.1-nice-to-have` | `v0.2` | `pre-bip-submission` | `cross-repo` | `v1+` | `external`
```

The `<short-id>` is a stable handle (e.g., `chunk-set-id-rename`, `nums-structural-audit`). Reference this id from commit messages when closing: `closes FOLLOWUPS.md chunk-set-id-rename`.

## Conventions for adding items

**During a review subagent run:** the reviewer should append to this file (one entry per minor item) and reference it in their report. Reviewers in parallel batches must not write to this file simultaneously — the controller appends afterwards from the consolidated reports.

**During an implementer subagent run:** if the implementer notices a side concern they explicitly chose not to fix in their commit, they append an entry here in the same commit.

**During controller (main-thread) work:** when wrapping a task, the controller verifies all minor items from that task's reviews are either resolved or recorded here.

## Tiers

- **`v0.1-blocker`**: must fix before tagging `mk-codec-v0.1.0`. Failing to fix = ship blocked.
- **`v0.1-nice-to-have`**: should fix before v0.1 if time permits, but won't block release. Document the deferral in v0.1's CHANGELOG/README.
- **`v0.2-nice-to-have`**: should land before v0.2 release if time permits but won't block; document deferral in v0.2's CHANGELOG.
- **`v0.2`**: explicitly deferred to v0.2.
- **`pre-bip-submission`**: not blocking v0.1 release, but MUST be resolved before formal BIP submission per D-11. Examples: NUMS structural audit, HRP collision check.
- **`cross-repo`**: depends on action in `descriptor-mnemonic` repo.
- **`v1+`**: deferred indefinitely.
- **`external`**: depends on work outside both repos.

---

## Open items

### `toolkit-mk-codec-0-5-determinism-note` — `mnemonic-toolkit`'s "mk1 re-encode is NOT string-deterministic" note goes false when it bumps to mk-codec 0.5.0 (companion)

- **Surfaced:** 2026-08-14, alongside D-16. `mk_codec::encode` now derives `chunk_set_id` from the payload, so re-encoding a card reproduces its strings byte for byte. `mnemonic-toolkit/crates/mnemonic-toolkit/src/word_card_adapter.rs` carries a module-doc section headed *"mk1 re-encode is NOT string-deterministic"* stating a re-emitted `mk1` string "is NEVER byte-identical to the original", plus matching inline comments (`:51`, `:152`, `:241`) contrasting mk1 against md1's hash-derived id.
- **Not yet actionable, deliberately.** The toolkit depends on the *published* `mk-codec = "0.4.1"` (`crates/mnemonic-toolkit/Cargo.toml:33`), not a path dependency, so those statements remain TRUE for the code it actually compiles. Editing them now would plant a claim that is false for the pinned codec. Established 2026-08-14 by reading the manifest — after the edit had been made and was then reverted.
- **Fix (when the toolkit bumps to mk-codec ≥ 0.5.0):** rewrite that module-doc section — mk1 becomes string-deterministic like md1 — and consider tightening its round-trip assertions from "compare the recovered payload" to additionally asserting the literal string, which the note says md1 already permits. No behavior change is required either way: the toolkit pins ids explicitly via `derive_mk1_chunk_set_id_for_slot` + `encode_with_chunk_set_id`, so its own output is unaffected by the default.
- **Status:** OPEN, blocked on a toolkit dependency bump. **Tier:** `cross-repo` (producer side: mk-codec 0.5.0, landed; consumer side: toolkit bump + doc rewrite). **Companion:** to be mirrored into `mnemonic-toolkit/design/FOLLOWUPS.md`.

### `sibling-gui-schema-v5-default-value-emission` — `mk gui-schema` emits version-1 JSON (no `default_value`), so mnemonic-gui cannot two-side its `mk` defaults drift gate (companion)

- **Surfaced:** 2026-07-11, mnemonic-gui FOLLOWUP-burndown batch (S2 / constellation-eval #6 extension). mnemonic-gui's `tests/schema_mirror_defaults_drift.rs` gates the toolkit (`mnemonic`, whose `gui-schema` is version 5 — per-flag `default_value` populated) two-sidedly (`default_value` + `choices`), but `mk gui-schema` is still **version 1**: it OMITS the `default_value` key on every flag (R0-verified live at pinned `mk-cli-v0.11.0` — 0 flags carry it). The GUI batch could therefore only extend the gate to `mk` **CHOICES-only** (3 `mk` dropdown flags) plus a SELF-ARMING one-sided guard ("IF the JSON ever carries a non-null `default_value` it must equal the hand mirror"), vacuously green until `mk` emits v5. A true two-sided `mk` defaults gate is infeasible until then.
- **Fix (if pursued):** bump `mk-cli`'s `gui-schema` emitter to v5 parity with the toolkit (populate each flag's `default_value` from its clap-derive default), release, then mnemonic-gui bumps its `pinned-upstream.toml` `mk` pin + re-points the S2 one-sided guard to a full two-sided gate. Needs an `mk-cli` release + a GUI pin bump — a future cross-repo cycle. (The 7 mirror-default backfills that ride this cross-repo item are all `md`/`ms` flags; `mk`'s dropdown defaults, if any, are already correctly mirrored — so `mk`'s value here is future-proofing the gate, 0 day-one backfill delta.)
- **Status:** OPEN. **Tier:** `cross-repo` (producer side: `mk gui-schema` emitter; consumer side: mnemonic-gui re-points the gate once the pin bumps). **Companion:** `mnemonic-gui/FOLLOWUPS.md` (primary) + `descriptor-mnemonic` + `mnemonic-secret` `design/FOLLOWUPS.md` `sibling-gui-schema-v5-default-value-emission`.

### `bsd-process-hardening-parity-procctl-rlimit-core` — `mk`'s `set_non_dumpable()` was a silent no-op on the BSDs (companion)

- **Surfaced:** 2026-06-23, the constellation-wide musl/BSD secret-hygiene recon (toolkit `design/SPEC_bsd_hygiene_and_freebsd_gate.md`, Cycle A). `mk`'s `set_non_dumpable()` in `crates/mk-cli/src/process_hardening.rs` was fenced `#[cfg(target_os = "linux")]` and a silent no-op on FreeBSD/OpenBSD/NetBSD — the anti-core-dump + anti-ptrace-introspection protection did not run, so an `mk` process on a BSD could be ptrace/ktrace-introspected and could drop a core file a secret (passed inline on argv/heap) spills into.
- **Status:** ✓ **RESOLVED (`mk-cli` 0.11.1, 2026-06-23).** Added a BYTE-IDENTICAL (across all four CLI crates) BSD cfg arm: `#[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]` doing (i) FreeBSD-only `procctl(P_PID, 0, PROC_TRACE_CTL, PROC_TRACE_CTL_DISABLE)` and (ii) all-three-BSD `setrlimit(RLIMIT_CORE, {0, 0})`. Best-effort. macOS/Windows remain a documented no-op. No `libc` bump. `mk-codec` NO-BUMP. No CLI flag / subcommand / output-shape change. Linux behavior unchanged.
- **Tier:** `cross-repo`. **Companion:** `mnemonic-toolkit` (primary spec author) + `descriptor-mnemonic` + `mnemonic-secret` `design/FOLLOWUPS.md` `bsd-process-hardening-parity-procctl-rlimit-core`.

### `freebsd-compile-gate-ci` — no CI leg compile-checked `mk`'s FreeBSD build / BSD hardening arm (companion)

- **Surfaced:** 2026-06-23, the BSD recon (Cycle C). Nothing in `mk`'s CI caught a Linux-only syscall/cfg/crate breaking the `cargo install`-on-FreeBSD path or the new BSD hardening arm.
- **Status:** ✓ **RESOLVED (NO-BUMP CI infra, 2026-06-23).** Added a `freebsd-compile-gate` job to `.github/workflows/ci.yml` running WHOLE-CRATE `cargo check --target x86_64-unknown-freebsd -p mk-cli` (NEVER `--lib` — `mk-cli` is bin-only with no `src/lib.rs`; `process_hardening` lives in the bin target, so `--lib` would be silent false-green). `x86_64-unknown-freebsd` is Tier 2 with Host Tools; bare `rustup target add` validated locally (the cross-rs fallback was not needed).
- **Tier:** `cross-repo` / `infra`. **Companion:** `mnemonic-toolkit` (toolkit-primary, `--lib`-correct) + `descriptor-mnemonic` + `mnemonic-secret` `design/FOLLOWUPS.md` `freebsd-compile-gate-ci`.

### `reproducible-builds` — bit-for-bit reproducible `mk` musl release binaries (companion; toolkit-led `reproducible-builds-musl` cycle)

- **Surfaced:** 2026-06-24, the constellation **`reproducible-builds-musl`** cycle (toolkit-led — `mnemonic-toolkit`), P3b (`mk` leg). The pre-cycle `musl-binaries.yml` shipped *static + checksummed* `mk` binaries (the `SHA256SUMS.<arch>` proves integrity) but NOT *bit-for-bit reproducible* ones: the default release build leaks the absolute build path into `.rodata` (`file!()`/panic-`Location` literals — also a `$HOME` PRIVACY leak) and the libsecp256k1 `cc` objects bake in `__DATE__`/`__TIME__` + host paths, so two builds from byte-identical source at different paths/times did NOT byte-match. The published hash was therefore an integrity statement, not a *provenance* one.
- **Where:** `.github/workflows/musl-binaries.yml` (the `musl-binaries` matrix job); `Cargo.lock` (committed); the only C dep is the vendored libsecp256k1 in `secp256k1-sys` (via `secp256k1` 0.29.1).
- **Status:** ✓ **RESOLVED 2026-06-24 — the toolkit-led `reproducible-builds-musl` cycle, P3b (`mk` leg).** The published `mk` musl binaries are now bit-for-bit reproducible:
  - **The `--remap-path-prefix` remap is ADDED**, in the **re-homed** release build (`.github/workflows/musl-binaries.yml` `musl-binaries`), not as a committed `.cargo/config.toml` value (a committed config value passes to rustc verbatim with no `$PWD` expansion → no-op + false assurance). The x86_64 leg runs `cargo build … --remap-path-prefix=/build/src=/build` inside the hermetic container at the fixed `/build/src`; the aarch64 (`cross`) leg uses `--remap-path-prefix=/project=/build` for cross's fixed internal mount. CFLAGS `-ffile-prefix-map` + `SOURCE_DATE_EPOCH` close the secp256k1-sys `cc`-under-musl leaks.
  - **The hermetic build is DELIVERED** via the **digest-pinned container** (`rust:1.85.0@sha256:0ff31c…` + musl-tools, homed in the toolkit's `Dockerfile.repro`, consumed BY BUILT-DIGEST) for x86_64 and the **digest-pinned `cross` image** (`Cross.toml`, `ghcr.io/cross-rs/aarch64-unknown-linux-musl@sha256:702154f5…`) for aarch64. **`rust-toolchain.toml`** (`channel = "1.85.0"`) was ADDED at the repo root so the committed compiler pin matches the `rust:1.85.0` Dockerfile base (md/ms already carried theirs; `mk` did not).
  - **Committed `vendor/`** (the full crates.io dep graph, INERT — no committed `[source]` block) makes the build `--locked --offline`. `mk` is **fork-free** (its transitive `md-codec` dep is the crates.io release, not a git fork; `miniscript` via crates.io `13.0.0`) → the **TWO-block** `--config` `[source]` activation (crates-io + vendored-sources; no git-fork stanza). Offline two-block resolution from committed `vendor/` empirically verified (EXIT 0; dropping `vendored-sources.directory` REDs EXIT 101 — the directory block is load-bearing).
  - **CI proves it** via the toolkit's reusable `reproducible-musl-build.yml` (the `repro` caller job; two-distinct-path double-build + cc-validate + gzip-residue), pinned at toolkit `6e37b18e`, runnable WITHOUT a release tag via `musl-binaries.yml`'s `workflow_dispatch` (on a bare dispatch `github.ref` is the branch, so the tag-gated `musl-binaries` build + release-upload job is skipped — only the gate runs). Per-binary verify recipe authored at `docs/verify-reproducibility.md`. All NO-BUMP (CI-infra + docs); the re-home fires on the next `mk-cli-v*` tag.
- **Tier:** ✓ RESOLVED — `cross-repo` / `infra`. **Companion:** the toolkit `reproducible-builds-musl` cycle (`mnemonic-toolkit` — `cycle-prep-recon-reproducible-builds-musl.md` + the P3 recon `design/P3_RECON_codec_repos.md`; the centralized recipe `reproducible-musl-build.yml` + `Dockerfile.repro` + `ci/repro/*.sh` + `Cross.toml`, pinned at toolkit `6e37b18e`) + `descriptor-mnemonic` (the FIRST codec re-home) + `mnemonic-secret` `design/FOLLOWUPS.md` `reproducible-builds`.

### `mstar-prepolicy-key-backup` — no policy-independent (pre-wallet) public-key backup; mk1 always binds to a policy/template

- **Surfaced:** 2026-06-20, design discussion (SeedHammer template-engraving thread — "what about generating + backing up keys *before* using them in a wallet?").
- **Where:** `crates/mk-codec/src/key_card.rs:24-58` (`KeyCard.policy_id_stubs: Vec<[u8;4]>`, mandatory); `crates/mk-codec/src/bytecode/encode.rs:24` (empty stub set → `Error::InvalidPolicyIdStubCount`). Cross: `descriptor-mnemonic crates/md-codec/src/identity.rs:50-53` (`WalletDescriptorTemplateId` is key-independent + origin-path-invariant).
- **What:** Every mk1 MUST declare ≥1 specific md1 policy/template (`policy_id_stubs` non-empty; the encoder rejects empty). So the constellation has NO artifact for backing up a *public* key (xpub) *before* any wallet/template exists. The canonical pre-wallet backup is the SEED (`ms1`/words/SeedQR) — but that is the SECRET, not a shareable/pre-engravable public key card. The "generate-and-back-up-keys-before-use" (key-first) workflow therefore cannot pre-mint or pre-engrave an mk1: the user must back up the seed, or wait until at least a template SHAPE is agreed (then bind to the key-independent `WalletDescriptorTemplateId` — partial: records the shape, not the `@N` slot→key assignment).
- **Decision needed (design item, NO code pending):** either (a) support an "unbound" / template-agnostic public-key card and define how it later binds to a policy/template + how `verify-bundle` treats a card with no policy binding (an unbound card loses the integrity link that makes a bundle verify as a coherent whole), or (b) declare seed-only (`ms1`) the canonical pre-wallet backup and document it (wont-fix). Re-evaluate alongside the constellation template-engraving work.
- **Analysis (2026-06-20) — leaning option (a), scoped (no decision finalized, no code):** support an UNBOUND mk1 (xpub + *optional* origin, NO `policy_id_stubs`) as an explicitly distinct artifact that makes **no coherence claim**. Load-bearing findings for the eventual brainstorm:
  1. **Watch-only recovery of a standard k-of-n needs only {xpubs, k, script-type, use-site}** — NOT cosigner order (`sortedmulti` sorts the *derived* pubkeys per BIP-67 → order-invariant) and NOT origins (origins are PSBT-signing metadata; they don't affect address derivation). So a 2-of-3 `wsh(sortedmulti)` is reconstructible from just the 3 xpubs + "2-of-3" by enumerating the ~3 standard script types and matching a known address — **no permutation search**.
  2. **The origin is the high-value optional field to KEEP** (drop the stub, keep the origin): the BIP-48 path pins script type (`…/48'/c'/a'/1'`=sh(wsh), `…/2'`=wsh), collapsing the script-type enumeration to one.
  3. **The permutation search** (`mnemonic-engrave` `seedhammer-template-engrave-key-search-time-estimate`) **only bites unsorted `multi` or distinct-origin/override slots** — a corner case, not the main recovery path.
  4. **Primary value = durably backing up the OTHER cosigners' xpubs** (you cannot re-derive those from your own seed) — standard multisig hygiene; for your OWN key the seed/`ms1` already suffices.
  5. **Design shape:** no stub ⇒ `verify-bundle`/`self_check_bundle` treat the card as **unbound** (it cannot prove "these N cards are THIS wallet"); recovery must terminate in an address / `--expect-wallet-id` confirmation.
  6. **Costs:** loses the integrity binding (verifiable coherence traded for pre-policy flexibility); partly redundant with the seed for one's own key; functionally "a steel-durable, BCH-error-corrected xpub + origin" (≈ a BIP-380 key expression).
  7. **It does NOT enable otherwise-impossible recovery** (standard `sortedmulti` is recoverable from xpubs+k regardless) — it is a durable *medium* for the recovery inputs, not an enabler.
- **Why deferred:** open design question (not a defect); held pending the m* multisig-template upgrade per the user's standing hold.
- **Status:** `open`.
- **Tier:** `cross-repo`.
- **Companion (LOCKSTEP — settling one MUST settle the other):** `mnemonic-toolkit/design/FOLLOWUPS.md` `mstar-prepolicy-key-backup`. This entry and its toolkit companion are a BOUND PAIR: any resolution (support an unbound card / wont-fix seed-only / re-scope) MUST update BOTH entries in the same change — neither may be closed alone. Related: `mnemonic-engrave/design/FOLLOWUPS.md` `seedhammer-template-engrave-key-search-time-estimate` (the key-first flow is its primary trigger) + `constellation-template-only-engraving`.

### `display-grouping-render-strip-v1` — ✓ RESOLVED (full cycle shipped; reconciled 2026-06-22) — standardized mstring display-grouping (`mk` CLI flags + intake strip; companion)

- **Surfaced:** 2026-06-15, the cross-constellation **mstring display-grouping** cycle (P3 = mnemonic-key). User-requested standardization of `ms1`/`mk1`/`md1` display output across all four CLIs (`mnemonic`/`md`/`ms`/`mk`).
- **Where:** `crates/mk-cli/src/format.rs` (NEW — `render_grouped`, `strip_display_separators`, `is_display_separator`, `parse_separator`; kept LOCAL to mk-cli, bin-only); `cmd/encode.rs` (`--group-size`/`--separator`); `cmd/mod.rs::read_mk1_strings` (interior strip — covers all 6 mk1-intake subcommands: decode/inspect/verify/repair/derive/address); canonical vectors `design/display-grouping-vectors.tsv` (+ `.sha256`, CI-pinned in the fmt job).
- **What (SHIPPED this cycle, mk-cli 0.9.0):** `mk encode` gains `--group-size <u16>` (default 5, `0`=unbroken) + `--separator <space|hyphen|comma>` (default space); text output is now **space/5 print-once** — a CORRECTIVE default-output change (`mk encode` emitted UNBROKEN before, diverging from the other CLIs). `--json` stays UNBROKEN. `read_mk1_strings` now strips ALL whitespace + `-` + `,` (was edge-only `.trim()`), so a grouped or unbroken card both re-ingest on every mk1-intake subcommand + the `-`→stdin path. **mk-codec UNCHANGED** (fns mk-cli-local; mk-codec tolerates no separators). Drift control = copy-with-checksum conformance vectors (canonical TSV authored in the toolkit; byte-identical copy + `.sha256` here; CI `sha256sum -c` + a bin-crate driver test).
- **Why deferred / residual:** P4 (toolkit) pin-bumps + collapses `format.rs` + regenerates goldens + updates both manuals; P5 (`mnemonic-gui`) `schema_mirror` flags + separator keyword dropdown. The canonical-vector checksum is a lagging drift gate; the leading control is the paired-PR discipline.
- **Status:** ✓ RESOLVED (reconciled 2026-06-22) — full cross-repo cycle shipped: P3 mk-cli 0.9.0 (this repo), P1 md-cli 0.7.0, P2 ms-cli 0.8.0, P4 toolkit v0.56.0, P5 mnemonic-gui v0.41.0. Verified at reconcile: `mk encode --group-size/--separator` live; vectors + `.sha256` present. Canonical record: `../../mnemonic-toolkit/design/FOLLOWUPS.md` (`display-grouping-render-strip-v1`).
- **Tier:** `cross-repo`.
- **Companion:** mnemonic-toolkit `design/SPEC_mstring_display_grouping.md` (canonical spec) + `design/FOLLOWUPS.md` (`display-grouping-render-strip-v1`, filed in P4) + descriptor-mnemonic + mnemonic-secret `design/FOLLOWUPS.md` (`display-grouping-render-strip-v1`, P1/P2).

### `mk-cli-repair-flag` — `mk repair` subcommand mirroring toolkit's `mnemonic repair`

- **Surfaced:** 2026-05-17, mnemonic-toolkit v0.22.0 brainstorm.
- **Where:** `crates/mk-cli/src/cmd/` (NEW subcommand).
- **What:** Add `mk repair <mk1>...` for mk1 BCH error-correction (regular + long codes via the already-public `mk_codec::string_layer::bch_decode::{decode_regular_errors, decode_long_errors}` per v0.3.1). Mirrors toolkit's `mnemonic repair --mk1`. Note: `mk_codec::decode` already does internal BCH correction within the same t=4 capacity, so this is primarily a UX-parity feature (explicit-fix-with-report vs silent-fix-during-decode) rather than a new capability.
- **Status:** `resolved 0ecbf1a` — `mk-cli-v0.4.0` (mnemonic-toolkit v0.22.x follow-ups cycle Phase A.3'; plan `/home/bcg/.claude/plans/nifty-wiggling-gosling.md` §2.A.2). New `cmd/repair.rs` consumes `mk_codec::string_layer::decode_string` (already-public BCH primitive) and surfaces `DecodedString` (`code`/`corrections_applied`/`corrected_positions`/`corrected_char_at`); exit 5 = REPAIR_APPLIED per D26; JSON envelope byte-matches toolkit's `RepairJson` schema per D27. 7 new integration cells in `tests/cli_repair.rs`. D25 handler-signature cascade (6 handlers `Result<()> → Result<u8>`) ships in the same release commit.
- **Resolution:** `0ecbf1a` (this repo) + cross-repo lockstep on `bg002h/mnemonic-toolkit` master (install.sh pin bump + manual chapter `## mk repair` section + companion FOLLOWUP closure) shipping concurrently.
- **Tier:** `cross-repo`
- **Companion:** `bg002h/mnemonic-toolkit` FOLLOWUPS.md `mk-cli-repair-flag` — closed lockstep at the cross-repo `docs(release)` commit on toolkit master.

### `from-md1-derivation-wire-version-skew` — `mk-cli/tests/round_trip.rs:45` `from_md1_derivation` fails `WireVersionMismatch { got: 0 }`

- **Filed:** 2026-05-17 (during v0.22.x follow-ups cycle Phase A.1' execution)
- **Status:** RESOLVED in mk-cli-v0.4.1 — md-codec dep bumped 0.32.1→0.34.0 and fixture refreshed against md-codec v0.34.0's canonical `pkh_basic.phrase.txt` (`md1yqpqqxzq2qwfv8urt848e`, replacing pre-v0.18-wire-format `md1qqpqqxyepwspuepy268e`). `from_md1_derivation` now passes.
- **Severity:** low (pre-existing failure on pristine main; predates this cycle)
- **Body:** the `from_md1_derivation` integration cell at `crates/mk-cli/tests/round_trip.rs:45` decodes an md1 fixture and fails with `WireVersionMismatch { got: 0 }` — the md1 fixture appears to have been authored against a pre-`mk-codec`/`md-codec` wire-version bump and was not refreshed. Cell has been failing silently for at least 3 release cycles. Fix: regenerate the md1 fixture against current md-codec, OR `#[ignore]`-gate the cell until a fresh fixture is available, OR delete the cell if md1-derivation is not in mk-cli's scope.
- **Surfaced by:** mnemonic-toolkit v0.22.x follow-ups cycle Phase A.1' (D25 handler-signature cascade). The cell was untouched by D25 but its failure became visible against the freshly-bumped Cargo.toml.

### `mk-cli-vector-corpus-inlined` — `crates/mk-cli/src/cmd/v0.1.json` is a working copy of `crates/mk-codec/tests/vectors/v0.1.json`

- **Surfaced:** v0.3 `mnemonic-gui` cycle crates.io publish round 2026-05-15. `mk-cli` `cargo publish --dry-run` rejected `include_str!("../../../mk-codec/tests/vectors/v0.1.json")` per cargo's "published package is self-contained" rule (the .crate tarball cannot reach outside the package dir).
- **Where:** `crates/mk-cli/src/cmd/vectors.rs:15` (`include_str!("v0.1.json")`) + `crates/mk-cli/src/cmd/v0.1.json` (34KB; working copy of the canonical mk-codec test fixture).
- **What:** The SHA-pinned v0.1 `mk-codec` test-vector corpus (SPEC §10, Reference implementation — was a phantom `§3.5.5` cite, repointed 2026-08-21) is duplicated in two locations: the canonical at `crates/mk-codec/tests/vectors/v0.1.json` (mk-codec's own tests consume this) and the working copy at `crates/mk-cli/src/cmd/v0.1.json` (mk-cli's `mk vectors` subcommand `include_str!`s this at compile time). When the corpus changes, both copies must sync manually; no compile-time or CI gate verifies byte-equality today.
- **Why deferred:** Quick crates.io publishability fix at commit `135651f`. Proper fixes require coordinated re-publish: (a) factor into `mk-codec` public API as a feature-gated `pub const VECTORS_V0_1_JSON: &str = ...`, then bump mk-codec + mk-cli; OR (b) feature-gate the `mk vectors` subcommand off by default in published `mk-cli` builds (matching the existing `gen-vectors` feature precedent in `mk-codec/Cargo.toml` for `gen_mk_vectors`).
- **Status:** `resolved 33f2ca2` — mk-codec 0.3.0 promotes the corpus to `pub mod test_vectors::V0_1_JSON` (canonical file moved to `crates/mk-codec/src/test_vectors/v0.1.json`); mk-cli 0.3.2 re-imports the const, dropping the 34KB working copy. Both crates published to crates.io 2026-05-15.
- **Tier:** `v1+`
- **Companion:** `descriptor-mnemonic/design/FOLLOWUPS.md` entry `md-cli-vectors-manifest-inlined` — same pattern in the md-cli side; resolved at descriptor-mnemonic commit `8a52bed` (md-codec 0.33.0 + md-cli 0.5.1).

### `bip-vector-adoption-v0_8` — cross-repo cycle: BIP-vector adoption v0.8.0 (no-scope companion)

- **Surfaced:** 2026-05-13. Cycle SPEC at `mnemonic-toolkit/design/SPEC_test_vector_audit_v0_8_0.md`. Plan at `/home/bcg/.claude/plans/v0_8_0-bip-vector-adoption.md`. R1 review at `mnemonic-toolkit/design/agent-reports/v0_8_0-phase-0-spec-plan-r1.md`.
- **Where:** No `mk-codec` / `mk-cli` source change. mk-codec's v0.7.1 audit matrix at `design/agent-reports/v0_7_1-bip-test-vector-audit-matrix.md` covered the BIP coverage relevant to this crate (BIP-32 xpub derivation delegated to `bitcoin v0.32`); no new gap was surfaced for this cycle by the cross-repo BIP-vector survey at `mnemonic-toolkit/design/agent-reports/v0_8_0-cross-repo-bip-vector-survey.md`.
- **What:** This entry exists for cross-repo audit symmetry per SPEC §5 ("`mnemonic-key` is OUT-OF-SCOPE for v0.8.0 — no new gap; mk-codec's v0.7.1 matrix carries the only relevant coverage and continues to delegate xpub-format / BIP-32 derivation to `bitcoin v0.32`. The `bip-vector-adoption-v0_8` entry in mnemonic-key reads: *'no scope for this cycle; included for cross-repo audit symmetry.'*"). Closes when the cycle's audit-matrix successor doc lands at `design/agent-reports/v0_8_0-bip-test-vector-audit-matrix.md` (Phase 4; even with no coverage delta, the no-op v0.8.0 matrix file replicates the v0.7.1 content with a SUPERSEDED header).
- **Status:** `resolved 6d43115` — PR #10 merged (docs-only no-scope companion; mk-codec carried no source change so no tag). Companion sibling-repo tags: ms-codec-v0.1.2 (mnemonic-secret 527c9c7), md-codec-v0.32.1 (descriptor-mnemonic ef00e07), mnemonic-toolkit-v0.9.1 (f036737).
- **Tier:** `cross-repo`
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md`, `descriptor-mnemonic/design/FOLLOWUPS.md`, `mnemonic-secret/design/FOLLOWUPS.md` — same `bip-vector-adoption-v0_8` short-id in each.

### `md-mk-private-key-surface-watch` — reopen md/mk Cycle A participation if this repo grows a private-key surface

- **Surfaced:** 2026-05-13, v0.9.0 Cycle A Phase 0 R3 architect-review I-R3-4 fold (drop md/mk symmetry-stubs); opened as a standalone tracker entry per Phase 3 hygiene-matrix R1 (Opus, finding C-1). SPEC §3 `OOS-md-mk` class. Primary tracker entry in `mnemonic-toolkit/design/FOLLOWUPS.md`.
- **Where:** This repo (`mk-codec` + `mk-cli`). Currently holds xpub / wallet-key material only — no private-key buffer.
- **What:** v0.9.0 Cycle A's secret-memory hygiene work (toolkit + ms repos; tags `mnemonic-toolkit-v0.9.2`, `ms-codec-v0.1.3`, `ms-cli-v0.2.2`, shipped 2026-05-13) dropped the no-scope-symmetry matrix stubs originally planned for md/mk repos because they have no secret material to audit. If this repo later gains a private-key surface (e.g., a future mk-codec xprv passthrough), this FOLLOWUP fires and Cycle A's hygiene discipline (Zeroizing + SAFETY anchors + matrix delta) reopens for mk.
- **Why deferred:** No secret material to audit today.
- **Status:** `open` (monitoring)
- **Tier:** `cross-repo`
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md` (primary tracker), `descriptor-mnemonic/design/FOLLOWUPS.md`, `mnemonic-secret/design/FOLLOWUPS.md` — same `md-mk-private-key-surface-watch` short-id.

### `manual-cli-surface-mirror` — `mk-codec` public-API changes must mirror to the toolkit-side user manual

- **Surfaced:** 2026-05-07, m-format-star user manual v0.1 release in `bg002h/mnemonic-toolkit` (`manual-v0.1.0` tag; toolkit PR #1).
- **Where:** Cross-repo coordination only; no `mk-codec` source change required at filing time. Future public-API additions (new `pub` items, removed re-exports, signature changes, `#[non_exhaustive]` field additions to `KeyCard`) must touch the manual side in lockstep — for v0.2+ this means both `mnemonic-toolkit/docs/manual/src/40-cli-reference/44-mk-cli.md` (flag surface) and the archived Rust API reference at `mnemonic-key/docs/MK_CODEC_RUST_API.md` (with the toolkit-side `44-mk-codec-rust.md` deleted in toolkit PR 2 of the v0.2 mk-cli cycle).
- **What:** v0.1 of the m-format-star user manual mirrored the *Rust API* surface only because `mk-codec` was library-only. With v0.2 the manual mirrors the `mk-cli` flag surface; the Rust API reference is archived in this repo at `docs/MK_CODEC_RUST_API.md`. Both surfaces are bound by the same lockstep-mirror invariant. The manual's `tests/lint.sh flag-coverage` step grep-gates `mk` flags from v0.2 onward (toolkit PR 2 commit 2a). **Companion:** primary entry `manual-cli-surface-mirror` in `mnemonic-toolkit/design/FOLLOWUPS.md`; sibling companions in `descriptor-mnemonic/design/FOLLOWUPS.md` and `mnemonic-secret/design/FOLLOWUPS.md`.
- **Why filed:** the manual is a separate artifact (its own `manual-v*` versioning); without an explicit mirror invariant, sibling-side API changes would silently drift the manual.
- **Status:** `open` (mirror invariant active for the lifetime of `mnemonic-toolkit/docs/manual/`)
- **Tier:** `cross-repo`

### `mk-cli-v0_2-toolkit-docs-mirror` — ✓ RESOLVED (toolkit PR 2 landed; reconciled 2026-06-22) — toolkit-side docs mirror for mk-cli v0.2 (companion)

- **Surfaced:** 2026-05-08, mk-cli v0.2 cycle (this repo's branch `mk-cli/v0_2`, plan `concurrent-cooking-scone`).
- **Where:** `mnemonic-toolkit` repo branch `mk-cli/docs-v0_2`. Toolkit PR 2 lands the manual chapter `docs/manual/src/40-cli-reference/44-mk-cli.md` (~600 lines), deletes `44-mk-codec-rust.md` (archived in this repo at `docs/MK_CODEC_RUST_API.md` in commit `1c74c70`), extends `tests/lint.sh` + `Makefile` for the 4-CLI shape, and rebuilds the manual / quickstart / ultraquickstart PDFs. Toolkit PR 2 → manual-v0.1.7 + quickstart-v0.1.4 + ultraquickstart-v0.1.2 patch-tag releases.
- **What:** This repo's PR 1 (commit `77bdb2f` adds the binary; commit `1c74c70` archives the Rust API doc; commit on this entry pins the v0.2 manual-mirror language in `CLAUDE.md`). The companion toolkit PR 2 lands the user-facing chapter and the lint-gate update so the four-CLI parity invariant holds end-to-end. **Companion:** primary entry `mk-cli` resolution in `mnemonic-toolkit/design/FOLLOWUPS.md` (moves from "Open" → "Resolved/Closed" with citation `Resolved by mk-cli-v0.2.0`).
- **Why filed:** Same lockstep-pattern as ms1-v01-payload-bracket-overflow-prefix-byte-incompatibility. Filing here makes it discoverable from this repo's tracker; closes when toolkit PR 2 merges.
- **Status:** ✓ RESOLVED (reconciled 2026-06-22) — toolkit PR 2 landed: the manual chapter `docs/manual/src/40-cli-reference/44-mk-cli.md` exists in the toolkit (18 KB), and mk-cli is at v0.10.1 (far past v0.2.0). The 4-CLI manual/lint parity invariant holds end-to-end. Status had lagged since the chapter shipped.
- **Tier:** `cross-repo`

### `ms1-v01-payload-bracket-overflow-prefix-byte-incompatibility` — ms1 v0.1 wire-format plan needs revision (BIP-93 codex32 length-bracket conflict with locked `0x00` prefix byte)

- **Surfaced:** 2026-05-03 pre-SPEC spike in `mnemonic-secret` repo (in conversation; before ms1's SPEC drafted). Companion: primary entry of same id in `mnemonic-secret/design/FOLLOWUPS.md`; mirror in `descriptor-mnemonic/design/FOLLOWUPS.md`.
- **Where:** Cross-repo coordination only; no md1/mk1 wire-format change required. Affects: ms1 v0.1 SPEC (not yet drafted) and downstream `mnemonic-toolkit` (when it lands) — both will need to know which payload kinds ms1 v0.1 actually emits (currently locked as {seed, entr, xprv}, likely to narrow).
- **What:** ms1 v0.1's `0x00` reserved-prefix byte (designed to make the v0.2 share-encoding migration non-breaking for v0.1 strings) pushes 64-B BIP-32 master seeds to 65-B payloads — one byte past BIP-93 codex32's long-code max (rust-codex32 v0.1.0 rejects with `InvalidLength(128)`). `xprv` (78 B) was never inside any BIP-93 bracket. Likely remediation: narrow ms1 v0.1 to `entr`-only payloads; defer `seed`/`xprv` to v0.2+ with their own framing. Awaiting user direction in the ms1 session.
- **Why deferred:** ms1-internal SPEC decision; no mk1 source change. Logged here so future sessions in this repo don't re-litigate the four-format-star payload assumptions when toolkit work begins.
- **Status:** `resolved 2026-05-03 — ms1 v0.1 shipped with Option A remediation: v0.1 narrowed to entr-only; seed/xprv deferred to v0.2+ with own framing. ms-codec v0.1.0 release commit ab374ed in mnemonic-secret; primary FOLLOWUPS entry there records full mechanics. mk1 source unchanged — this entry was a coordination flag only. Four-format-star payload assumptions for downstream toolkit work: ms1 emits entr only in v0.1.`
- **Tier:** `cross-repo`

### `mc-codex32-extraction-retired-2026-05-03` — original shared-crate plan retired in favor of ms1 adopting `rust-codex32` directly

- **Surfaced:** 2026-05-03, ms1 plan-mode brainstorm in the `descriptor-mnemonic` repo (plan file: `/home/bcg/.claude/plans/c-ultimately-what-we-quirky-avalanche.md`). Companion: same-id entry in `descriptor-mnemonic/design/FOLLOWUPS.md`.
- **Where:** Cross-repo design / process. Affects `mnemonic-key/CLAUDE.md` (line 38 retirement language already updated 2026-05-03), `descriptor-mnemonic/CLAUDE.md` (mirrored), `descriptor-mnemonic/design/DECISIONS.md` D-13 (still records "fork-now-refactor-later" — historically accurate, no change needed), and the future cross-repo `PATTERNS.md` doc that will replace the shared-crate plan.
- **What:** Closure Q-9 originally specified that md1 and mk1 would extract their shared BIP-93 BCH plumbing into a third sibling crate `mc-codex32` once both formats hit v1.0 with cross-validated conformance vectors. With the addition of a third sibling format ms1 (HRP `ms`, repo `bg002h/mnemonic-secret`) that adopts BIP-93 codex32 *directly* via Andrew Poelstra's `rust-codex32` crate, the calculus changed: md1 and mk1 use HRP-mixed BCH with per-format target residues that are NOT upstreamable to `rust-codex32`'s vanilla BIP-93 implementation, and ms1 doesn't need them either. There is no longer shared code worth extracting — only a shared *pattern* (HRP-mixed BCH with per-format target residue) that is better captured as documentation. md1↔mk1 BCH plumbing stays forked indefinitely; the pattern will be documented in a future cross-repo `PATTERNS.md`.
- **Why deferred:** Decision was locked during ms1 plan-mode r1..r5 review convergence on 2026-05-03; CLAUDE.md updates landed in lockstep. The `PATTERNS.md` doc itself is non-blocking and can be drafted opportunistically when the next BCH-plumbing concern surfaces in either repo.
- **Status:** `wont-do — superseded by ms1 adopting rust-codex32 directly (2026-05-03 cross-repo decision)`. CLAUDE.md retirement language landed same day.
- **Tier:** `cross-repo`

### `chunk-set-id-rename` — rename "wallet identifier" to `chunk_set_id` in md1 (resolved)

- **Surfaced:** 2026-04-29 mk1 closure-design pass (Q-5(d)).
- **Where:** `descriptor-mnemonic` repo — BIP draft `bip/bip-mnemonic-descriptor.mediawiki` line ~188; `md-codec` reference implementation symbols carrying "wallet identifier" naming; mk1's own SPEC §2.5 already uses `chunk_set_id` per closure lock.
- **What:** md1 v0.8.0 shipped with the 20-bit chunked-header random tag named "wallet identifier" — a name that conflicts with `Policy ID` and `Wallet Instance ID` and means neither. Closure design Q-5 locks the rename to `chunk_set_id` across both repos. Wire format unchanged; this is purely a documentation and code-symbol rename.
- **Why deferred:** Lives in the descriptor-mnemonic repo, not this one. mk1's spec already uses the new name.
- **Sequencing requirement:** the rename MUST land in md-codec (likely a docs-and-symbols-only release, e.g. md-codec v0.9.0) **before** mk1's BIP draft is submitted. mk1's BIP cites md1 by field name; mk1 cannot publish referencing a name md1 itself does not use.
- **Status:** `resolved by md-codec-v0.9.0` ([release](https://github.com/bg002h/descriptor-mnemonic/releases/tag/md-codec-v0.9.0), merge commit `9eeb9ab` in `bg002h/descriptor-mnemonic`). The rename landed across ~85 sites / ~150 references in md-codec docs + symbols. mk1's BIP-submission gate is cleared. Cross-update pass on the mk1 side: BIP §"Naming and identifiers" updated past-tense; DECISIONS D-15 sequencing-requirement updated past-tense.
- **Tier:** `cross-repo`

### `md-per-N-path-tag-allocation` — md1's per-`@N` path bytecode tag allocation (Q-4) (resolved)

- **Surfaced:** 2026-04-29 mk1 closure-design pass (Q-4).
- **Where:** `descriptor-mnemonic` repo — md1 bytecode tag table; new tag in unallocated `0x36+` range, or backfill `0x24-0x32`.
- **What:** mk1 declares the authority-precedence semantics (mk1's `origin_path` is authoritative; md1's per-`@N` path is descriptive). The wire-format question of which tag byte md1 uses is an md-repo decision. mk1 cannot answer it.
- **Why deferred:** Lived in the descriptor-mnemonic repo's next phase. md1's parallel entry (`md-per-at-N-path-tag-allocation` in `descriptor-mnemonic/design/FOLLOWUPS.md`) was scheduled whenever per-`@N` paths became a planned md release feature.
- **Status:** `resolved by md-codec-v0.10.0` ([release](https://github.com/bg002h/descriptor-mnemonic/releases/tag/md-codec-v0.10.0), merge commit `172830a` in `bg002h/descriptor-mnemonic`). md1 allocated `Tag::OriginPaths = 0x36` and reclaimed header bit 3 as the OriginPaths flag; per-`@N` divergent origin paths are now first-class on the policy card. mk1's BIP §"Authority precedence (MK ↔ MD path information)" pins the cross-format precedence semantics; no mk1-side wire-format change was required. mk1 cross-update pass on 2026-04-29 (post md-codec v0.10.0 ship): BIP §"Authority precedence" updated past-tense; SPEC §5.1 updated past-tense; DECISIONS Q-4 / closure-design §Q-4 + §3 item (2) updated past-tense.
- **Tier:** `cross-repo`

### `nums-structural-audit` — structural-relationship audit of `MK_REGULAR_CONST` / `MK_LONG_CONST` (resolved at md1's bar)

- **Surfaced:** 2026-04-29 mk1 closure-design pass (Q-1, captured as pre-BIP-submission audit item (1)).
- **Where:** design / cryptography review.
- **What:** Verify there are no accidental structural relationships between the locked target constants and the BIP 93 BCH polynomial. Required: weight-distribution analysis under the new target, intersection of mk1 codeword space with md1 and codex32 codeword spaces, confirmation that error-correction guarantees (8-character detection, 4-substitution correction) hold under the new constants.
- **Why deferred:** Not a v0.1 implementation gate; gates formal BIP submission. Andrew Poelstra is the natural reviewer per D-11.
- **Status:** `resolved at md1's bar` (2026-04-29 cross-update pass). md1 / md-codec ship with the same NUMS construction (truncate top-N bits of `SHA-256(domain_string)`) and chose to document the construction in the BIP itself with a Python reproducer rather than commission a separate structural audit; `md`'s BIP §"Why new target constants?" is the audit trail. mk1 already meets that bar: BIP §"Why new target constants?" carries the equivalent reproducer for `b"shibbolethnumskey"`; SPEC §2.3 carries the same; and `consts.rs::tests::nums_constants_reproduce_from_domain` reproduces the construction at runtime (`cargo test`-enforced). The original FOLLOWUPS entry called for an external Poelstra structural review — a higher bar than md1 chose. Per the project's "don't adopt a higher bar than md1" principle, the entry is closed at the audit-trail-in-BIP level. If a future reviewer (Poelstra or other) volunteers a structural pass, it can land as a strengthening note in the BIP without re-opening this gate.
- **Tier:** `pre-bip-submission`

### `slip-0173-register-mk-hrp` — file SLIP-0173 PR registering `mk` HRP (resolved)

- **Surfaced:** 2026-04-29 cross-update pass after closing `hrp-mk-collision-check`. md1 filed a parallel PR (#2011 at satoshilabs/slips) registering `md` as a defensive measure; mk1 follows the same pattern.
- **Where:** [satoshilabs/slips](https://github.com/satoshilabs/slips) PR adding one row to `slip-0173.md`. Draft PR text + diff at `design/SLIP_0173_PR_DRAFT.md`.
- **What:** Defensive registration of the `mk` HRP in SLIP-0173 to close off future collision risk from independent Bitcoin-family projects. The registration is a docs-level act in the SatoshiLabs registry; no code change in mk-codec, no wire-format implications, no binding consequence beyond the registry record.
- **Why deferred:** Single user-action item (file the PR under the maintainer's GitHub account). The `hrp-mk-collision-check` audit at `design/AUDIT_hrp_mk_collision.md` cleared the technical gate; this entry tracks the actual PR filing.
- **Status:** `resolved 2026-04-29 — PR filed at https://github.com/satoshilabs/slips/pull/2012`. The requested action (FILE the PR) is complete; merge state is now tracked externally on SatoshiLabs review cadence and is no longer an mk1-side deferral. Parallel to md1's `slip-0173-register-md-hrp` (PR #2011 at the same repo, also still in external-review state). If #2011 merges first, #2012 will need a one-line rebase to insert `mk` after `md` rather than after `Lightning Network`; otherwise the two PRs are mergeable in either order.
- **Tier:** `pre-bip-submission` (closed; awaiting upstream merge tracked separately)

### `hrp-mk-collision-check` — formal HRP `mk` collision verification (resolved)

- **Surfaced:** 2026-04-29 mk1 closure-design pass (D-9 / pre-BIP-submission audit item (2)).
- **Where:** SLIP-0173 (informal segwit-HRP registry); recent bitcoin-dev mailing-list archives; BIPs PR history.
- **What:** Search for any soft `mk` claim before formal SLIP-0173 registration. None expected, but confirmation is the registration gate. Alternatives `mx`, `mkc`, `mpk` documented in D-9 if collision is found.
- **Why deferred:** Not a v0.1 gate; gates formal HRP registration.
- **Status:** `resolved` — see [`design/AUDIT_hrp_mk_collision.md`](AUDIT_hrp_mk_collision.md). SLIP-0173 has no `mk` registration; closest neighbours (`ms` BIP 93, `md` Mnemonic Descriptor, `mm` Miden, `my` Myriad) are at Hamming distance 1 but BIP 173 HRP-mixing prevents cross-HRP false-positive validation (≈ 2⁻⁶⁵ collision probability), and mk1's NUMS-derived target residues are independent from md1's and codex32's. Formal SLIP-0173 registration of `mk` is folded into the BIP-submission workflow.
- **Tier:** `pre-bip-submission`

### `bip-cross-reference-completeness` — BIP draft cross-reference audit (resolved)

- **Surfaced:** 2026-04-29 mk1 closure-design pass (pre-BIP-submission audit item (3)).
- **Where:** `bip/bip-mnemonic-key.mediawiki` — final cross-reference pass before submission.
- **What:** mk1's BIP draft must cross-reference: BIP 93 (codex32 plumbing reuse), BIP 32 (xpub serialization), BIP 380 (origin notation), BIP 388 (wallet policy / Policy ID semantics), and the published md1 BIP (linkage protocol, shared-parser conventions, `chunk_set_id` field). Any post-rename of "wallet identifier" → `chunk_set_id` in md1 (see `chunk-set-id-rename` above) MUST land before mk1's draft is finalized.
- **Why deferred:** Final pre-submission audit step; depends on `chunk-set-id-rename` landing first.
- **Status:** `resolved` — see [`design/AUDIT_bip_cross_reference_completeness.md`](AUDIT_bip_cross_reference_completeness.md). 74 cross-references audited across 8 categories; 9 drifts found (1 blocker, 3 important, 5 minor) and all 9 fixed inline. Notable fixes: removed phantom `Error::FingerprintFlagMismatch` cite (retired in v0.1.0 Phase 4); added `Error::MixedHeaderTypes` to §"Decoder validity rules" (added in v0.1.1 Phase 1); refreshed the stale "rename in flight" claim for `chunk_set_id` (md-codec v0.9.0/v0.9.1 has shipped); fixed BIP 380 attribution in SPEC §3.2; corrected several internal heading-quote mismatches. `chunk-set-id-rename` cross-repo dependency is now noted as resolved-on-md1-side; mk1's BIP draft is internally consistent and parity-correct with md1 v0.9.1.
- **Tier:** `pre-bip-submission`

### `decoder-error-variant-parity` — Error-variant ↔ negative-vector parity

- **Surfaced:** 2026-04-29 mk1 closure-design opus review pass (pre-BIP-submission audit item (4)).
- **Where:** `crates/mk-codec/src/error.rs` (variants), `crates/mk-codec/tests/vectors/v0.1.json` (corpus).
- **What:** Every reject case in SPEC §4 validity rules MUST map to a uniquely-named `Error` variant in the reference crate, and every variant MUST have at least one planned negative test vector. Mirrors md-codec's 30-negative-vectors-one-per-Error-variant conformance contract.
- **Why deferred:** v0.1 implementation will define the Error variants; the *parity gate* (every variant has a vector, no orphaned variants, no variantless reject paths) is checked just before BIP submission and v1.0 release.
- **Status:** `resolved 1e42354 + 59878ca` (v0.1.1 Phase 3 + Phase 3 review fixup). 22 negative vectors N1..N21, N23 cover every `Error` variant reachable from `decode`'s string-input path; `every_error_variant_has_negative_vector` integration test enforces variant coverage. `Error::CardPayloadTooLarge` is documented exempt (encoder-only — no decoder path can trigger it). The Phase 3 fixup commit `59878ca` reshaped N17 to actually trigger `InvalidPathComponent` (LEB128 overflow at 6 × 0x80) — the original 1e42354 form surfaced as `UnexpectedEnd` and left `InvalidPathComponent` exempt. Compile-time exhaustiveness via strum is recorded as `error-variant-exhaustiveness-gate-strum` for v0.2.
- **Tier:** `pre-bip-submission`

### `md-path-dictionary-0x16-gap` — md1 path dictionary missing testnet 0x16 entry (resolved)

- **Surfaced:** 2026-04-29 mk1 v0.1 Phase 2 BIP review (commit 4728230).
- **Where:** `descriptor-mnemonic` repo — md1 BIP `bip-mnemonic-descriptor.mediawiki` §"Path dictionary" lines ~339-349. Testnet rows list 0x11, 0x12, 0x13, 0x14, 0x15, 0x17 — **0x16 omitted** (no testnet pair for mainnet 0x06 = `m/48'/1'/0'/1'`, BIP 48 nested-segwit multisig testnet).
- **What:** Mainnet has 0x06 (`m/48'/0'/0'/1'`, BIP 48 nested-segwit multisig) but the testnet companion 0x16 (`m/48'/1'/0'/1'`) is absent from md1's published BIP table. mk1's spec and BIP both claim "exact dictionary mirrors md1's `Tag::SharedPath` table byte-for-byte"; mk1 inherits the gap. mk1 v0.1 BIP §"Origin path encoding" footnotes this — `0x16` is reserved-pending-md1-update — but the cleanest fix is to add the missing 0x16 row in md1.
- **Why deferred:** Lives in the descriptor-mnemonic repo. Not blocking mk1 v0.1 wire-level interop because no encoder can legitimately emit 0x16 today (md1 would reject).
- **Status:** `resolved by md-codec-v0.9.0 + mk-codec-v0.2.0`. md-codec v0.9.0 ([release](https://github.com/bg002h/descriptor-mnemonic/releases/tag/md-codec-v0.9.0)) added the 0x16 row to md1's path-dictionary table. mk-codec v0.2.0 closed the parallel gap on the mk1 side: added `(0x16, "m/48'/1'/0'/1'")` to `STANDARD_PATHS`, regenerated the corpus with V18 exercising the indicator, rolled `GENERATOR_FAMILY` to `"mk-codec 0.2"` (Q-10: minor bumps roll the family token). Wire-additive: v0.1.x decoders reject v0.2-emitted 0x16 strings.
- **Tier:** `cross-repo`

### `chunked-header-total-chunks-wire-encoding-clarification` — SPEC §2.5 wording on `total_chunks` field

- **Surfaced:** 2026-04-29 mk1 v0.1 Phase 5 string-layer implementation.
- **Where:** mk1 SPEC §2.5 ("String-layer header" / chunked variant); mk1 BIP §"String-layer header" / "Chunked".
- **What:** The chunked-header `total_chunks` field was documented as "5 bits, range 1..=32," but 32 distinct values 1..=32 do not fit in 5 bits (which hold 0..=31). The mk-codec v0.1 reference implementation resolves the mismatch by encoding `count - 1` on the wire (wire 0..=31 → semantic 1..=32). The same gap applied to `chunk_set_id` endian convention — "20 bits" was silent on packing order.
- **Resolution (2026-04-29, Phase 5 review fixup):** added explicit "Wire encoding for `total_chunks`" (`count − 1`) and "Wire encoding for `chunk_set_id`" (big-endian 5-bit-symbol order) paragraphs to both `design/SPEC_mk_v0_1.md` §2.5 and `bip/bip-mnemonic-key.mediawiki` §"Chunked header". The reference implementation already encoded both correctly; this is purely a documentation tightening.
- **Status:** `closed`
- **Tier:** `pre-bip-submission`

### `error-variant-exhaustiveness-gate-strum` — replace runtime substring gate with a compile-time variant-iteration check

- **Surfaced:** 2026-04-29 v0.1.1 Phase 3 review (I-1, commit 1e42354).
- **Where:** `crates/mk-codec/tests/vectors.rs::every_error_variant_has_negative_vector`.
- **What:** The milestone v0.1.1 plan §3.3.2 specified an in-crate exhaustive `match` over `Error` variants for compile-time enforcement of negative-vector coverage. The implementation reverted to a runtime substring gate (`assert_variant_covered("...")`) because `#[non_exhaustive]` blocks integration-test exhaustive matching even for in-crate test targets — rustc treats integration tests as separate crates. The runtime gate fails when a vector is missing for a known variant, but it doesn't fire when a *new* variant is added without a corresponding `assert_variant_covered` call. The same gap applies to `error.rs::tests::parameterized_variants_render` and `static_variants_render` — both are hand-curated lists.
- **Why deferred:** Two viable resolutions, both v0.2-grade:
  1. Add `strum = { version = "0.26", features = ["derive"] }` as a dev-dep and `#[derive(strum_macros::EnumIter)]` on `Error`. The test iterates `Error::iter()` and asserts coverage for every variant. This is the path md-codec uses for its `error_coverage` test.
  2. Move the gate into `crates/mk-codec/src/error.rs::tests` (a unit-test module inside the crate), where exhaustive matching IS compile-time-checked even with `#[non_exhaustive]`. Pair with a dynamic JSON-loading helper so the unit test reads the vector corpus.
- **Status:** `resolved 901596a` (v0.2.0 Phase 1). Took option 1 with a small adaptation: instead of deriving `EnumIter` directly on `mk_codec::Error` (parameterized variants make construction-via-strum awkward), used a hand-written mirror enum `ErrorVariantName` at `crates/mk-codec/tests/error_coverage.rs` matching md-codec's exact precedent. Two tests gate the corpus: `every_error_variant_is_exercised_or_explicitly_exempt` (forward direction) and `every_negative_vector_maps_to_a_known_variant` (reverse direction; catches typos / stale vectors).
- **Tier:** `v0.2-nice-to-have`

### `vector-corpus-dictionary-coverage` — v0.1 corpus exercises only 4 of 13 path-dictionary entries

- **Surfaced:** 2026-04-29 mk1 v0.1 Phase 6 review (M-1, commit 053a54c).
- **Where:** `crates/mk-codec/tests/vectors/v0.1.json` (V1..V8 fixture set).
- **What:** The v0.1 vector corpus exercises std-table indicators 0x03 (BIP 84), 0x05 (BIP 48 segwit-v0 mainnet), 0x07 (BIP 87), and 0x15 (BIP 48 testnet) plus the 0xFE explicit-path codec. Missing: 0x01 (BIP 44), 0x02 (BIP 49), 0x04 (BIP 86), 0x06 (BIP 48 nested-segwit mainnet), and the testnet entries 0x11, 0x12, 0x13, 0x14, 0x17. A third-party encoder could pass all 8 v0.1 vectors while still mishandling BIP 44/49/86 mainnet inputs.
- **Why deferred:** The internal encoder unit test `bytecode/path::round_trip_all_standard_paths` already cycles every dictionary entry; the gap is in the cross-implementation conformance corpus, not in encoder correctness. Closing the gap is straightforward (one fixture per missing indicator) but expands the corpus from 8 to ~14 vectors; defer to the pre-bip-submission corpus expansion.
- **Status:** `resolved 2417401 + fd6a407` (v0.1.1 Phase 2 + v0.2.0 Phase 2). v0.1.1 added V9..V17 covering 9 of the 10 missing indicators; v0.2.0 added V18 for 0x16 after md-codec v0.9.0 / mk-codec v0.2.0 closed the wire-additive parallel gap. Corpus now exercises every closure-locked path-dictionary entry (14 std-table + 0xFE explicit).
- **Tier:** `pre-bip-submission`

### `cross-chunk-hash-test-fixture-stability` — Phase 5 perturbation test fixture brittleness

- **Surfaced:** 2026-04-29 Phase 5 review (M-3, commit 12c54f8).
- **Where:** `crates/mk-codec/src/string_layer/pipeline.rs` test `decode_rejects_perturbed_cross_chunk_hash`.
- **What:** The test perturbs the last byte of the last chunk's fragment and re-encodes, asserting `CrossChunkHashMismatch`. Under the current fixture this works, but the test depends on the perturbation not landing somewhere the BCH t=4 correction silently un-perturbs into a CRC-valid bytecode. A future fixture change could mask the test. Cleanest fix: perturb in 5-bit-symbol space *after* re-encoding, or pin a perturbation pattern at BCH-distance > 4 from any valid codeword in the chunk's data part.
- **Why deferred:** Test is currently green; the brittleness is potential, not actual. v0.1-nice-to-have.
- **Status:** `resolved 8685608 + 8df9910` (v0.1.1 Phase 1 Task 1.1 + Phase 1 review fixup). Replaced with `decode_rejects_5_symbol_burst_in_last_chunk_data_part` which perturbs at the 5-bit-symbol layer **past the chunked header** (chars 11..16); a 5-symbol burst always exceeds BCH `t = 4` correction radius. Accept set widened to `{CrossChunkHashMismatch, BchUncorrectable}`. The Phase 1 fixup commit `8df9910` moved the perturbation from chars 3..8 (inside the chunked header) to chars 11..16 (post-header) so the test's accept set stays tight against actual code paths.
- **Tier:** `v0.1-nice-to-have`

### `pipeline-decode-mixed-header-error-naming` — `ChunkedHeaderMalformed` variant overloaded

- **Surfaced:** 2026-04-29 Phase 5 review (M-5, commit 12c54f8).
- **Where:** `crates/mk-codec/src/string_layer/pipeline.rs::decode` — the `[SingleString, Chunked, ...]` and `[Chunked, SingleString, ...]` rejection paths surface as `Error::ChunkedHeaderMalformed("…")`. The variant name suggests a chunked-set issue; the actual condition is "header types disagree across the supplied strings." Consider adding a dedicated `MixedHeaderTypes` Error variant (or a more specific `String`-parameterised variant) when the v0.2 wire format admits more chunk types and the discrimination matters.
- **Why deferred:** Reachable only through user error; current message text is clear. Variant proliferation has its own cost. v0.1-nice-to-have.
- **Status:** `resolved 8685608` (v0.1.1 Phase 1 Task 1.2). Added `Error::MixedHeaderTypes`; migrated `pipeline.rs:137` (forward direction) and `chunk.rs:171` (reverse direction); preserved `chunk.rs:124` defense-in-depth as `ChunkedHeaderMalformed`. CHANGELOG calls out the message-text change for downstream consumers.
- **Tier:** `v0.1-nice-to-have`

### `encode-with-chunk-set-id-singlestring-silent-ignore` — explicit `chunk_set_id` is silently dropped

- **Surfaced:** 2026-04-29 Phase 5 review (M-6, commit 12c54f8).
- **Where:** `crates/mk-codec/src/string_layer/pipeline.rs::encode_with_chunk_set_id`.
- **What:** When the bytecode lands in single-string territory, the `chunk_set_id` parameter is silently ignored. This is friendly but masks a Phase-6-vector-regenerator failure mode: if the SingleString-vs-Chunked cutoff drifts, vectors pinned with explicit chunk_set_id may stop testing what they intended. Consider returning `Err(Error::ChunkedHeaderMalformed("chunk_set_id supplied but encoding is SingleString"))` when the override is supplied and the bytecode fits in a single string. Alternative: document that the test harness should assert the `chunked vs single` plan before pinning.
- **Why deferred:** The Phase-6 vector corpus generator (next phase) will surface this if it happens; better to defer the API decision until the regenerator is concrete.
- **Status:** `wont-fix — moot per SPEC §2.4 (SingleString unreachable for v0.1 conforming KeyCards).`
- **Closure note:** Closed during v0.1.1 Phase 1 Task 1.3 (`design/MILESTONE_v0_1_1.md`). The smallest valid v0.1 bytecode is 80 bytes (1+1+4+1+73), already above SINGLE_STRING_LONG_BYTES = 56; the SingleString branch in `encode_with_chunk_set_id` is dead code under the v0.1 wire format, and the `chunk_set_id` argument is therefore never silently dropped under any conforming input.
- **Sequencing requirement:** if a future format extension lands a smaller bytecode (e.g., the Compact-65 mode discussed in SPEC §3.6, which would drop `xpub.version` + `xpub.parent_fingerprint` and bring some bytecodes below 56 bytes), this item MUST be re-opened **before the format extension ships**. The silent-drop semantics is friendly today but masks an encoder-side determinism bug under any wire format that makes SingleString reachable. Any future smaller-bytecode design pass (or a Compact-65-shaped FOLLOWUPS entry) MUST cite this requirement and re-open the issue.
- **Tier:** `v0.1-nice-to-have`

### `path-dictionary-mirror-stewardship` — formalize mk1↔md1 path-dictionary inheritance contract (retired in mk-codec v0.2.2)

- **Surfaced:** 2026-04-29 mk1 v0.1 Phase 2 BIP review open observation (commit 4728230).
- **Where:** mk1 SPEC §3.5; mk1 BIP §"Origin path encoding"; md1 BIP §"Path dictionary".
- **What:** mk1's path dictionary was originally contractually identical to md1's `Tag::SharedPath` table. If md1 allocated new dictionary entries (e.g., closing the 0x16 gap, or adding new BIP-style accounts in future md1 revisions), mk1 was to inherit the allocation by the byte-for-byte mirror clause. The contract was formalized in md-codec v0.9-p3 (commit `abbec54`).
- **Why deferred:** Originally process / stewardship concern, not a v0.1 release blocker.
- **Status:** `resolved 6509f8e` (mk-codec v0.2.2 docs-only patch). md-codec v0.11 (per [`descriptor-mnemonic/design/SPEC_v0_11_wire_format.md`](https://github.com/bg002h/descriptor-mnemonic/blob/main/design/SPEC_v0_11_wire_format.md) §1.4 — "Wire-layer dictionaries (path, use-site-path, shape). Considered and rejected for architectural cleanliness") dropped the md1 path dictionary entirely; md1 now encodes paths explicitly via `OriginPath`. The mirror invariant therefore has no md1-side anchor: there is nothing left to mirror. mk-codec v0.2.2 retired the mirror clause across the mk-codec source doc-comments (`crates/mk-codec/src/bytecode/path.rs::STANDARD_PATHS` rustdoc + module docs), `design/SPEC_mk_v0_1.md` §3.5 (added "Path dictionary divergence note (v0.2.2)"), and `bip/bip-mnemonic-key.mediawiki` §"Origin path encoding". mk1's standard-table dictionary is now documented as **mk1-internal** (standalone). md-codec v0.11+ does not carry a sibling table; the `descriptor-mnemonic/CLAUDE.md` cross-repo coordination block notes the retirement under "Recently retired".
- **Tier:** `cross-repo`

### `mnemonic-gui-schema-mirror` — companion to `bg002h/mnemonic-gui` schema gate

- **Companion:** `bg002h/mnemonic-gui` `FOLLOWUPS.md` entry `mnemonic-gui-schema-mirror`; CI gate at `.github/workflows/schema-mirror.yml`.
- **Where:** This CLI's clap-derive `Args` blocks for every subcommand the GUI surfaces (v0.1: `mk inspect`; v0.2+: encode/decode/verify/test-vectors).
- **What:** The `mnemonic-gui` GUI mirrors this CLI's clap-derive flag surface at pinned tag `mk-cli-v0.2.0`. Any flag add / remove / rename / `conflicts_with` / `required_unless_present_any` change in this repo's CLI surface must land in lockstep with a companion `mnemonic-gui` PR that bumps the schema + the `pinned-upstream.toml` tag for this CLI. The `mnemonic-gui` CI gate runs `cargo install --locked --git <this-repo> --tag <pin>` + `cargo test --test schema_mirror`, so drift surfaces as a CI failure.
- **Status:** `open` (mirror-invariant; tracking only — every flag-surface PR carries this lockstep work).
- **Tier:** `v1 / mirror-invariant`

### `error-bchuncorrectable-doc-says-8-for-long` — `Error::BchUncorrectable` doc reads "8 for long" but both codes are t=4

- **Surfaced:** 2026-05-29, mk-codec test-hardening cycle (theme 2 T2-doc).
- **Where:** `crates/mk-codec/src/error.rs:56` — `/// substitution capacity (4 for regular, 8 for long).`
- **What:** The parenthetical reads as a correction count, but the long code `BCH(108,93,8)` has `t = 4` (the `8` is the designed minimum distance / syndrome count). Both regular and long correct up to 4 substitutions (`string_layer/bch.rs:376,451`; `bch_decode.rs:566` rejects `deg > 4`). Reword to "(t = 4 for both; the trailing 8 in BCH(•,•,8) is the min-distance, not the correction count)".
- **Why deferred:** doc-only; no behavior impact. Fold into any error-surface touch.
- **Status:** `open`
- **Tier:** `docs`

### `mk1-depth-child-lossless-by-construction-unenforced` — encoder drops xpub.depth/child_number and reconstructs from path WITHOUT validating agreement

- **Surfaced:** 2026-05-29, mk-codec test-hardening cycle (theme-1 strategy design; `design/SPEC_mk_codec_test_hardening.md` §1.1).
- **Where:** `crates/mk-codec/src/bytecode/xpub_compact.rs:4` (drops depth/child), `:85-106` (`reconstruct_xpub` rebuilds them from `origin_path`), `bytecode/encode.rs` (`XpubCompact::from_xpub` silently drops). SPEC `design/SPEC_mk_v0_1.md:263,301` claims "lossless by construction" + removes `XpubDepthMismatch`.
- **What:** The "lossless by construction" claim holds ONLY when the caller passes `xpub.depth == origin_path.len()` and `xpub.child_number == origin_path.last()`. Nothing enforces this; a depth-4 xpub + 3-component path silently round-trips to a DIFFERENT xpub. Decide: (a) re-introduce encode-time `XpubDepthMismatch` (genuinely lossless), OR (b) document the lossy contract + pin it with a test. The toolkit compensates downstream (`mnemonic-toolkit/crates/mnemonic-toolkit/src/synthesize.rs:494-503` depth check) — option (a) would let it drop that.
- **Why deferred:** behavior/contract decision (likely MINOR bump + toolkit coordination), out of the test-only test-hardening cycle's scope. The cycle's theme-1 strategy sidesteps it by building the xpub from the path (depth/child consistent by construction).
- **Status:** `resolved bc4c338` — mk-codec 0.3.2: `encode_bytecode` rejects depth/child-mismatched cards via the new `Error::XpubOriginPathMismatch` (covers BOTH depth and terminal child; option (a)). `SPEC_mk_v0_1.md` §3.6/§4 re-framed as an encoder-side invariant (decoder cannot detect — no on-wire depth). The toolkit's compensating check (`mnemonic-toolkit/.../synthesize.rs:494-503`, companion `mk1-depth-child-compensating-check-watch`) is now reviewable-for-removal but kept as defense-in-depth this cycle.
- **Tier:** `v0.4`
- **Companion:** `mnemonic-toolkit` FOLLOWUP `mk1-depth-child-compensating-check-watch`.

### `mk1-no-path-depth0-support` — mk1 carries no origin path for a depth-0 / no-path key (WIF, master)

- **Surfaced:** 2026-05-30, toolkit-side discovery during the mk-codec 0.3.2 re-pin (a `mnemonic bundle --slot wif=…` card builds a depth-0 xpub with an empty `origin_path`; the 0.3.2 guard rejected it, and even pre-guard the wire couldn't decode it). Design directive: "permissive on input, expressive on output; no path applies, no path is included on the wire."
- **Where:** `crates/mk-codec/src/bytecode/path.rs` (`decode_explicit_path` accepted only `count 1..=10`), `xpub_compact.rs:85-106` (`reconstruct_xpub` `.expect()`d a non-empty path), `bytecode/encode.rs` (the 0.3.2 `XpubOriginPathMismatch` guard rejected empty paths via the child clause). `design/SPEC_mk_no_path_support.md` (R1-GREEN spec).
- **What:** A raw WIF / non-HD master key has no derivation path; mk1 must carry none on the wire and round-trip a depth-0 xpub. 0.4.0: `decode_explicit_path` accepts explicit `count == 0` → empty path; `reconstruct_xpub` empty → `depth 0` / child `Normal{0}`; the encode guard accepts a consistent depth-0 card (`expected_child = path_child.unwrap_or(Normal{0})`) while still rejecting genuine disagreement. Wire-additive (reuses `0xFE 0x00`), so MINOR.
- **Why deferred:** N/A — shipped in mk-codec 0.4.0 / mk-cli 0.5.0.
- **Status:** `resolved 82c015e` — mk-codec 0.4.0. SPEC_mk_v0_1.md §3.5/§3.6/§4 updated (E1-E9); `SPEC_mk_depth_child_enforcement.md` superseded-in-part (E10). No new error variant; no GUI/manual lockstep.
- **Tier:** `v0.4`
- **Companion:** `mnemonic-toolkit` FOLLOWUP `mk1-wif-bundle-depth0-invalid-card` (toolkit re-pin to 0.4.0 + error-mirror + verify-bundle round-trip regression).

### `rustfmt-drift-fn-signature-collapse-3-files` — current stable rustfmt collapses fn signatures that origin/main keeps multi-line (CI `fmt --check --all` latent failure)

- **Surfaced:** 2026-05-29, mk-codec test-hardening cycle (Phase 3 verification).
- **Where:** `crates/mk-cli/src/cmd/repair.rs:65`, `crates/mk-cli/tests/cli_repair.rs:366`, `crates/mk-codec/src/string_layer/bch.rs:271` (`polymod_run` signature). All on origin/main.
- **What:** The repo is edition 2024. Current stable/nightly rustfmt collapses short multi-line fn signatures / call args to one line, but origin/main was last formatted with an older rustfmt that kept them multi-line. `cargo fmt --check --all` (CI `.github/workflows/ci.yml:60-61`) with a current `dtolnay/rust-toolchain@stable` therefore flags these 3 files — a latent CI-fmt failure that surfaces on the next push, NOT caused by any feature change. Fix: a one-shot `cargo fmt --all` chore commit (mechanical, no behavior change).
- **Why deferred:** out of scope for the test-only mk-codec test-hardening cycle (touches production source); pre-existing repo-hygiene condition. The cycle's own new test files are edition-2024 fmt-clean.
- **Update (2026-06-10, mk-cli v0.8.0 cycle):** now the **SOLE remaining mnemonic-key CI red** — the companion Windows `vector_file_sha256_matches_pin` failure was fixed (`.gitattributes` stale-path, commit `47de269`). Re-measured: `cargo fmt --all` on current toolchains rewrites **5 files / ~+241 −68** — the drift has GROWN since this entry (the v0.7.0 SLIP-0132 cycle landed `slip132.rs` +92, `tests/cli_slip132.rs` +187, `tests/cli_output_class.rs` +18 under the old rustfmt, plus the original `mod.rs`/`output_advisory.rs`/`bch.rs`). KEY (de-risks the fix): **stable + beta + 1.85 all fail rustfmt IDENTICALLY** across all 3 OSes → they agree on the target format, so a single `cargo fmt --all` is deterministic and satisfies every CI toolchain (the "rustfmts disagree" worry does NOT apply to these files). **Recommend the fix commit ALSO add a `rust-toolchain.toml` pin** (or document a fixed fmt toolchain) so the format stops re-drifting on each rustfmt release — otherwise this recurs every cycle. Own commit, not bundled into a feature release.
- **Status:** **resolved** (2026-06-10 chore commit, NO-BUMP). (1) One-shot `cargo +1.95.0 fmt --all` — exactly 5 files / +241 −68, verified clean under BOTH 1.95.0 and 1.85.0 (R0 round-3 re-proved the one-pass claim empirically); the CURRENT drift set was `mk-cli/src/cmd/mod.rs`, `src/output_advisory.rs`, `src/slip132.rs`, `tests/cli_output_class.rs`, `tests/cli_slip132.rs` — NONE of this entry's eponymous 3 files (they had drifted back to clean under newer rustfmt). (2) Recurrence fix DEVIATES from this entry's rust-toolchain.toml lean, with verified rationale: `dtolnay/rust-toolchain` runs `rustup default`, and rustup precedence puts a committed `rust-toolchain.toml` ABOVE the default — the file would hijack all 9 matrix lanes (the 1.85 MSRV lane would stop testing 1.85). Instead: a dedicated `fmt` CI job pinned to **1.95.0** (bump deliberately + reformat in the same commit), the 9× redundant per-matrix Rustfmt step removed, and `release-on-tag` `needs` gains `fmt` (it was fmt-gated only via the matrix). (3) BONUS unmask-proofing (R0-r2 I3): `ci.yml`'s `vectors-roundtrip` still pinned the pre-move corpus path `tests/vectors/v0.1.json` (same `33f2ca2` move-class as the `47de269` .gitattributes fix) and had been SKIPPED on every run since the fmt red began — curing fmt would have unmasked it as the next CI red; corrected to `src/test_vectors/v0.1.json` in the same commit (+ the README:50 link, the only other live stale reference). Plan + 3 R0 rounds: `design/PLAN_rustfmt_drift_pin.md`, `design/agent-reports/rustfmt-drift-pin-plan-r0-round{1,2,3}-review.md`.
- **Tier:** `ci-hygiene`

### `gitattributes-lf-rule-stale-path-windows-hash-drift` — `.gitattributes` LF rule missed the moved vector corpus (RESOLVED mk-cli v0.8.0 cycle)

- **Surfaced + resolved:** 2026-06-10, mk-cli v0.8.0 ship (CI investigation). Commit `47de269`.
- **What:** `vector_file_sha256_matches_pin` (`crates/mk-codec/tests/vectors.rs:108`) failed on ALL windows-* runners across releases. The `.gitattributes` `eol=lf` rule still targeted `crates/mk-codec/tests/vectors/v0.1.json`, but the corpus had moved to `crates/mk-codec/src/test_vectors/v0.1.json` (cf. `mk-cli-vector-corpus-inlined`); the live file fell through to `* text=auto`, so Windows checkouts (`core.autocrlf=true`) converted LF→CRLF and the byte-level SHA-256 drifted. **Fix:** repoint to `crates/mk-codec/src/test_vectors/*.json` (globbed). `git ls-files --eol` confirms `eol=lf` now applies; index + working tree already LF (no renormalization). CI verified Test green on all 9 matrix jobs (run 27278493675). LESSON: `.gitattributes` path rules are not rename-safe — same citation-drift class as line-ref drift; glob the directory.
- **Status:** `resolved`
- **Tier:** `ci-hygiene`

### `mk-slip0132-prefix-acceptance` — accept SLIP-0132 extended-key prefixes (ypub/zpub/Ypub/Zpub + testnet upub/vpub/Upub/Vpub) on `mk encode` / `mk verify --xpub`

- **Surfaced:** 2026-06-01, mk-cli A2 cycle (SPEC `design/SPEC_mk_slip0132_acceptance.md`; plan `design/IMPLEMENTATION_PLAN_mk_slip0132_acceptance.md`; reviews `design/agent-reports/mk-slip0132-spec-R0-review.md`, `mk-slip0132-plan-R0-review.md`, `mk-slip0132-plan-R1-review.md`).
- **Where:** `crates/mk-cli/src/slip132.rs` (new module — CLI input-convenience normalization); `crates/mk-cli/tests/cli_slip132.rs` (integration cells A2–A3).
- **What:** `mk encode` and `mk verify --xpub` now accept the full SLIP-0132 set: ypub/zpub/Ypub/Zpub (mainnet BIP-49/84 + BIP-48 1′/2′ multisig) and upub/vpub/Upub/Vpub (testnet counterparts). Normalization is a 4-byte version-byte swap at the base58check layer; key material is unchanged. A stderr note names the original prefix (e.g. `note: --xpub was a zpub (BIP-84 P2WPKH); normalized to xpub`). A prefix↔origin-path script-type mismatch (e.g. zpub with `m/49'/0'/0'`) is REFUSED (exit 64 UsageError) with an actionable message naming the disagreement. mk-codec is UNTOUCHED — normalization lives entirely in the CLI (`slip132.rs`), duplicating the toolkit's `slip0132.rs` table; byte-parity is CI-guarded by `slip132_version_bytes_match_slip0132`.
- **Why deferred:** N/A — shipped in mk-cli v0.7.0 (this cycle).
- **Status:** `resolved 24ba2c7` — mk-cli **v0.7.0** (A1–A3 commits `95118e8` + `1772fca` + `24ba2c7`). No sibling companion (mk-only; mk-codec untouched; no GUI/manual lockstep).
- **Tier:** `v0.7`

### `output-type-stderr-advisory-sibling-sweep-mk-md` — add the output-class stderr advisory to this CLI (constellation cycle B, Phase 2)

- **Surfaced:** 2026-05-31, mnemonic-toolkit cycle B Phase 1 ship (mnemonic + ms shipped the always-emit 3-class stderr advisory).
- **What:** Add the always-emit one-line stderr classification of stdout's security nature — byte-identical wording to `mnemonic-toolkit/crates/mnemonic-toolkit/src/secret_advisory.rs` (`warning: stdout carries private key material (can spend) …` / `note: stdout is watch-only …` / `note: stdout is a keyless descriptor template (no keys)`) — to every output-producing subcommand; inert subcommands emit nothing. mk → watch-only (decode/derive/address/inspect). md → template (decode/encode — md1 is the keyless template, the class's first real exercise) + watch-only (address). Cross-repo byte-parity test.
- **Why deferred:** non-secret outputs; benign interim silence (over-caution, no fund-loss path) vs the secret-bearing mnemonic/ms surfaces shipped in Phase 1.
- **Status:** Resolved by the output-class-advisory Phase 2 cycle — mk-cli **v0.6.1** + md-cli **v0.6.2** + toolkit **v0.38.3** add the always-emit 1-line stderr output-class advisory (mk→watch-only; md→template, plus watch-only for `md address`); completes the constellation-wide 'no advisory line ⟺ inert stdout' invariant. Per-phase reviews persisted in mnemonic-toolkit `design/agent-reports/output-type-advisory-phase2-*`.
- **Tier:** `next-cycle`
- **Companion:** `mnemonic-toolkit` FOLLOWUP `output-type-stderr-advisory-sibling-sweep-mk-md` + `output-type-stderr-advisory` (Phase 1).

### `mk-slip0132-byte-parity-test-self-referential` — `slip132_version_bytes_match_slip0132` self-referentially declares its own byte array

- **Surfaced:** 2026-06-01, mk-cli A2 phase review M1 (minor; filed as FOLLOWUP per reviewer recommendation).
- **Where:** `crates/mk-cli/src/slip132.rs` — `slip132_version_bytes_match_slip0132` test (~line 145).
- **What:** The `slip132_version_bytes_match_slip0132` test declares its own 8-entry byte-constant array and round-trips each entry through `detect_and_normalize`, confirming the variant mapping is correct. This catches a one-sided or transposition edit (change one arm in production but forget the test array, or vice versa), but a coordinated edit — the same wrong byte introduced to BOTH the test array AND the matching production arm in `detect_and_normalize` — would pass green while silently mis-normalizing that prefix to the wrong canonical key. Options: (a) pin a published BIP-49/BIP-84 extended-key test vector (a known real ypub or zpub string from the BIP itself) and assert that `detect_and_normalize` produces the expected canonical xpub — a real-key anchor that cannot be faked by editing both sides in sync; (b) `include`-compare the test byte array against the toolkit's `slip0132.rs` table (cross-crate byte-parity, already implied by the module-level comment but not mechanically enforced). Low priority — byte-parity to the CI-tested toolkit table is currently verified by code review; no key-material error has been observed. The self-referential test still catches most accidental edits; this is a hardening gap, not a correctness gap.
- **Why deferred:** cosmetic hardening; no correctness issue; fixing requires sourcing published test vectors or adding a cross-crate comparison.
- **Status:** `resolved` — test-hardening T4-c (2026-07-10, mk-codec/mk-cli test-only NO-BUMP). Delivered option (a) for the **zpub arm**: `cli_slip132.rs::published_bip84_zpub_normalizes_and_matches_own_version_swap` pins the authoritative BIP-84 published zpub (`zpub6rFR7y4Q2Aij…`, bip-0084.mediawiki:75) through `mk encode --xpub` (mk-cli is bin-only → observed via the CLI), anchored to that published string's own base58check payload — a real-key anchor that cannot be faked by a coordinated both-sides edit. **Residual (Low — note, not a re-open):** only the zpub arm (1 of 8 SLIP-0132 entries) is published-vector-anchored; ypub/Ypub/Zpub + testnet arms remain self-referential, and the canonical-target constant `XPUB_MAINNET_V` is still test-local (a three-way coordinated edit is theoretically green, further fenced by coin-type/path checks). R0 GREEN (`mnemonic-toolkit:design/agent-reports/test-hardening-T4-postimpl-whole-diff.md`).
- **Tier:** `hardening`
- **Severity:** Low

### `mk-vectors-pretty-out-help-mismatch` — `mk vectors --pretty` help text wrongly claimed it was "Ignored when `--out` is supplied" (RESOLVED mk-cli v0.10.2)

- **Surfaced:** Wave-3 constellation help-text-correction cycle (W3-3). Canonical entry lives in the toolkit `design/FOLLOWUPS.md` (slug `mk-vectors-pretty-out-help-mismatch`); this is the mk-cli companion record.
- **What:** The clap doc-comment on `--pretty` (`crates/mk-cli/src/cmd/vectors.rs:22` — the `mk vectors --help` text) read "Indent the JSON output for human readability. Ignored when `--out` is supplied." This was WRONG: `write_per_fixture_files` (`vectors.rs:53-83`) branches on `pretty` and pretty-prints each per-fixture file written under `--out`, so `--pretty` IS honored. The help now states `--pretty` "Also applies to each per-fixture file when `--out` is supplied." Pure help-text/doc-comment correction — no flag, no API, no wire/behavior change; the code was already correct.
- **Fix:** reword the `--pretty` doc-comment; pin the corrected contract with a new `vectors_pretty_out_writes_indented_files` integration test (`crates/mk-cli/tests/round_trip.rs`) that asserts `mk vectors --pretty --out <DIR>` writes indented per-fixture files. `mk-codec` untouched; no flag-NAME change, so the GUI `schema_mirror` / `gui-schema` gates are unaffected (gui-schema emits no help text).
- **Status:** `resolved` — mk-cli **v0.10.2** (SemVer-PATCH, help-text-only). Spec `design/SPEC_wave3_mk_vectors_help.md`; R0 review `design/agent-reports/wave3-mk-cli-r0-review.md` (GREEN 0C/0I).
- **Tier:** `ci-hygiene`
- **Companion:** toolkit `design/FOLLOWUPS.md` slug `mk-vectors-pretty-out-help-mismatch` (canonical; flips `open → resolved` in the toolkit doc lane). GUI prose-mirror of the `--pretty` help string (`mnemonic-gui` `VECTORS_FLAGS`) handled in its own decoupled GUI lane — no CI gate compares help prose across repos.

### `canonical-payload-bytes-for-word-card` — additive `KeyCard::canonical_payload_bytes()` accessor (landed NO-BUMP; PATCH+publish at toolkit P6)

- **Surfaced:** 2026-06-25, **P0** of the toolkit's **Word-Card encoding** feature (BIP-39-word ECC re-encoding of `mk1`/`md1` payloads). **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md::word-card-encoding-finish-plan-and-implement` + plan `design/IMPLEMENTATION_PLAN_word_card_encoding.md` §2/§7-P0.
- **WHAT:** two additive `pub fn`s on `KeyCard` (`crates/mk-codec/src/key_card.rs`): `canonical_payload_bytes(&self) -> Result<Vec<u8>>` (the **deterministic pre-chunking bytecode**, invariant to the per-encode CSPRNG `chunk_set_id` which lives in the string layer) + `from_canonical_payload_bytes(&[u8]) -> Result<KeyCard>`. Pure facades over the already-`pub` `bytecode::encode_bytecode`/`decode_bytecode`; no visibility widening, no wire/behavior change. KATs `tests/canonical_payload.rs` (4, incl. cross-`chunk_set_id` determinism). `main@7cbd5da`; per-phase R0 GREEN (`mnemonic-toolkit/design/agent-reports/word-card-p0-r0-round-1.md`).
- **Status:** ✓ **RELEASED 2026-06-26 — `mk-codec 0.4.1` published to crates.io** (`main@31369a8`, tag `mk-codec-v0.4.1`; CHANGELOG `[0.4.1]`). The toolkit (`mnemonic-toolkit-v0.74.0`) now pins `mk-codec = "0.4.1"` and consumes the accessor in its `mnemonic word-card` CLI. **Tier:** `feature` (cross-repo companion). **DONE.**

### `vendor-freshness-pr-gate` — no PR-time guard that `vendor/` satisfies `Cargo.lock` (companion to mnemonic-toolkit)

This repo commits a `vendor/` tree consumed by the `--offline --locked` reproducible build, but has NO leading PR-time check that it stays in sync with `Cargo.lock` — the same latent bug that broke `mnemonic-toolkit` **v0.74.0**'s reproducible release (a codec dep bump without `cargo vendor` → the tag-triggered repro build could not resolve, caught only at the release tag).

- **Status:** ✓ **RESOLVED (2026-06-28)** — ported `ci/repro/vendor-freshness.sh` + `.github/workflows/vendor-freshness.yml` (TWO-block fork-free form; defensive git-source tripwire added so a future git dep fails closed rather than silently mis-resolving). Empirically verified FRESH→exit 0, STALE→exit 1 (vendor restored byte-clean); workflow runs on PR + push to the default branch, path-filtered. **Tier:** `ci`. **Companion:** `mnemonic-toolkit` `design/FOLLOWUPS.md::vendor-freshness-pr-gate` (RESOLVED there 2026-06-26) + `docs/verify-reproducibility.md`.

### `md-mk-k-of-n-shares-plan` — plan K-of-N share encoding for md1 and mk1 (kept, not retired)

- **Surfaced:** 2026-11-28 incomplete-CLI survey (`/mnt/project-files/incomplete-cli-2026-11-28/md-mk-ms.md` finding 9): the CLAUDE.md files promise "K-of-N share encoding is planned across the family in v0.2+, ms1 first", but no spec, plan, FOLLOWUP or BIP text tracked it. ms1 ships K-of-N (`ms split`/`combine`, `mnemonic ms-shares`); md1 and mk1 do not.
- **What:** write the design for splitting an md1 policy card and an mk1 key card into K-of-N shares (threshold, share index and set id in the header; BCH stays the per-format fork), then the codec and CLI verbs (`split`/`combine`, matching `ms`).
- **Ruling:** Brian, 2026-11-28: "I don't want to retire either. If they don't work right, warn and don't exit 0." So the feature stays planned; until it ships, any path that meets something it cannot handle correctly warns and exits nonzero, never 0.
- **Status:** OPEN (planning; no design yet).
- **Tier:** `feature` / cross-repo.
- **Companion:** `descriptor-mnemonic/design/FOLLOWUPS.md` → `md-mk-k-of-n-shares-plan` (md1 leg, primary).

### `impl-bch-erasure-decoding-md-mk` — port erasure-aware BCH decoding to mk1 (+ md1 companion), then re-upgrade the BIP MUST

- **Surfaced:** 2026-07-10, cross-repo BIP-alignment cycle. Consolidated bug list `mnemonic-toolkit/design/BUGLIST_bip_alignment_cycle_2026-07-10.md` (downgrade-ledger DG-1); mk1 SPEC `design/SPEC_mk1_bip_alignment.md` §Part-2 C-I3. The mk1 BIP specified erasure-aware BCH decoding as MUST/REQUIRED (lines 145-146). Ground-truth check (this cycle): mk-codec does NOT implement it — `mk repair` (`bch.rs`) performs BCH **substitution**-error correction only (t=4, regular and long code). Erasure decoding exists ONLY in the separate `wc-codec` word-card RS layer, a different codec entirely. This cycle downgraded the BIP MUST → SHOULD/informative rather than ship a normative claim the reference decoder doesn't meet.
- **Why:** shared `POLYMOD_INIT 0x23181b3` BCH construction (algorithm-identical to md1, HRP/target differ) means the code distance supports erasure correction in principle; the decoder just doesn't implement it. Port erasure-marking + erasure-aware decoding to mk-codec's `bch.rs`, then re-upgrade the BIP §Checksum text back to MUST. Fix in lockstep with the md1 companion leg (algorithm parity).
- **Status:** OPEN.
- **Tier:** `feature` / cross-repo.
- **Companion:** `descriptor-mnemonic/design/FOLLOWUPS.md` → `impl-bch-erasure-decoding-md-mk` (md1 leg).

### `impl-guided-recovery-md-mk` — implement guided/constrained-radius recovery search for mk1 (+ md1 companion), then re-upgrade the BIP

- **Surfaced:** 2026-07-10, cross-repo BIP-alignment cycle (`mnemonic-toolkit/design/BUGLIST_bip_alignment_cycle_2026-07-10.md` DG-2; mk1 SPEC `design/SPEC_mk1_bip_alignment.md` §Part-2 C-I3, lines 145/150). The mk1 BIP specified guided/constrained-radius recovery search as REQUIRED/SHOULD-adjacent; ground truth: `mk repair` performs BCH substitution-correction only, no structure-elicited candidate search. Downgraded REQUIRED → SHOULD this cycle.
- **Why:** mirrors the md1 companion gap exactly (`repair` does BCH correction, not guided search); `wc-codec`'s single-deletion candidate search (word-card feature) is the nearest prior art to adapt.
- **Status:** OPEN.
- **Tier:** `feature` / cross-repo.
- **Companion:** `descriptor-mnemonic/design/FOLLOWUPS.md` → `impl-guided-recovery-md-mk` (md1 leg).

### `impl-confidence-tier-reporting-md-mk` — implement 4-tier confidence/outcome/method reporting for mk1 repair (+ md1 companion), then re-upgrade the BIP

- **Surfaced:** 2026-07-10, cross-repo BIP-alignment cycle (`mnemonic-toolkit/design/BUGLIST_bip_alignment_cycle_2026-07-10.md` DG-3; mk1 SPEC `design/SPEC_mk1_bip_alignment.md` §Part-2 C-I3). The mk1 BIP specified the same 4-tier confidence/outcome/method reporting ladder as MUST; ground truth: `mk repair` reports corrections but no tiers. Downgraded MUST → SHOULD this cycle.
- **Why:** mirrors the md1 companion gap exactly; keep the honest substitution-correction reporting `mk repair` already does, ledger the tier ladder as future work.
- **Status:** OPEN.
- **Tier:** `feature` / cross-repo.
- **Companion:** `descriptor-mnemonic/design/FOLLOWUPS.md` → `impl-confidence-tier-reporting-md-mk` (md1 leg).

### `mk1-bip-presubmission-nits` — pre-submission nits for the mk1 BIP (V19 parent-fingerprint, pinned-SHA embedding, BCH notation sweep)

- **Surfaced:** 2026-07-10, cross-repo BIP-alignment cycle (`mnemonic-toolkit/design/BUGLIST_bip_alignment_cycle_2026-07-10.md`; SPEC `design/SPEC_mk1_bip_alignment.md`). Three items deferred as pre-BIP-submission nits, not part of this cycle's alignment/honesty scope:
  - **(a) V19 depth-0 vector's xpub carries a nonzero parent fingerprint** (`0x10203013`) at depth 0. BIP-32 mandates `0x00000000` for master (depth-0) key serializations. Fix: regenerate V19 with `parent_fp = 0` — this churns the V19 fixture AND the pinned corpus SHA-256 (`tests/vectors.rs V0_1_SHA256`, already re-pinned once this cycle for the C-C2 depth-0 vector addition — this nit would require a SECOND re-pin, so batch it into the same regeneration pass if possible).
  - **(b) Embed the literal pinned corpus SHA-256 in the BIP §Test Vectors.** Currently the BIP references the corpus SHA as a floating pointer (cite the value, not just "see `tests/vectors.rs`") — an implementer verifying conformance should be able to check the corpus hash against a value printed IN the BIP text itself, not just in the source tree.
  - **(c) Sweep `BCH(n,k,8)` notation to `BCH(n,k)`** across ~20 mk-codec source-comment / design-doc sites. The BIP's own normative text was already corrected this cycle (minimum distance d≥9; "8" is the *detection* radius, not a code parameter) — see F-A6/MK1-I2 (`error.rs:57`, lines 29/480/504 of the BIP). This item is the mechanical sweep of the STALE `BCH(n,k,8)` shorthand across the remaining source-comment and design-doc sites that weren't touched by this cycle's targeted fixes.
- **Why deferred:** (a) and (b) are pre-BIP-submission polish, not correctness bugs in shipped code (V19 decodes fine; it's a documentation/test-vector-hygiene nit against BIP-32's own MUST). (c) is pure notation cleanup, batchable with any future doc pass rather than urgent.
- **Status:** OPEN. Tier `pre-bip-submission` per this repo's existing tier convention — MUST be resolved before formal BIP submission, not blocking any release.
- **Tier:** `pre-bip-submission`.

### `stub-keyed-wallet-binding-at-mint` — bind key cards to the KEYED wallet identity, not just the policy shape (pre-v1.0 window: no compat burden)

- **Surfaced:** 2026-08-30, the wallet-form-converter R0 (descriptor-mnemonic
  `design/agent-reports/R0-converter-spec-r1.md` C1, measured): cards minted
  via `--from-md1` against a KEYLESS md1 carry a stub invariant to keys,
  origins and fingerprints — two different wallets both minted stub
  `a235ee75`. (This entry deliberately restates NO formula internals —
  its first draft did, and the converter R0 r3 measured both claims
  false (r3 I4: a live mint stamps `559e64b2` where the story
  predicted otherwise, and mk's own test suite names the template-mode
  WalletPolicyId value BUGGY). The OBSERVED behaviour the converter
  spec builds on: one fixture wallet yielded keyless-mint stub
  `5b48af35`, keyed-mint stub `232214e4`, and composed-under-split-set
  WalletPolicyId `ced22709` — three values, one wallet, all
  legitimate.)
- **The upgrade:** at mint time, when all cosigner pubkeys are available
  (they normally are — backup creation), derive the stub from the full
  keyed WalletPolicyId so a foreign same-shape card can NEVER seat in the
  converter or on the device. Changes `--from-md1`'s inputs (needs the key
  set or the keyed card) and the stub's meaning; the converter's seating
  rule 1 and its CE-1 accepted-limitation vector row are the waiting
  consumers — CE-1's row flips from "seats, address differs" to "refused"
  when this lands.
- **Operator ruling 2026-08-30, verbatim: "there are no engraved plates
  besides test plates and backward compatibility will not matter until
  v1.0 is launched."** So: landed BEFORE v1.0, this change carries NO
  compat burden — no migration story, no dual-stub acceptance window, no
  re-engraving of real backups. The cheap window closes at v1.0; after
  that this becomes a dual-acceptance design. Schedule accordingly.
- **DESIGN OBLIGATION (r3 M4, recorded while cheap):** a keyed stub
  binds a wallet PLUS ONE ORIGIN DECLARATION (`232214e4` ≠ `ced22709`
  for one wallet, measured), so the mint-time upgrade MUST define a
  canonical origin treatment (or stamp multiple stubs) — otherwise the
  "legitimate card, different declaration" refusal this upgrade exists
  to prevent reappears at mint time.
- **Status:** OPEN.
- **Tier:** `feature` / cross-repo — **THREE-repo lockstep (r3 I4):
  `mnemonic-toolkit` mints the same stubs and flips with mk and md
  together.**
- **Companion:** `descriptor-mnemonic/design/FOLLOWUPS.md` → `stub-keyed-wallet-binding-at-mint` (converter leg).

### `device-csid-mismatch-warning` — engraver scan flow surfaces the R6 warning

- **Surfaced:** 2026-08-31, the chunk_set_id walk (W11/W12,
  `design/WALK_chunk_set_id_2026-08-31.md`). Operator ruled "Same
  warning everywhere", then scheduled the device leg as post-cycle
  burndown.
- **What:** when the device's scan accumulator (fork `gui/`, grouping
  keyed by `ChunkSetID`) completes a reassembled set whose stamped id
  differs from the content-derived id, surface the same warning
  content as `mk decode` (spec contract 2's (declared, derived) pair
  + remedy), fork-native UI form. Content parity is the acceptance.
- **Owning phase:** post-cycle burndown of the chunk_set_id cycle
  (operator ruling W12). Depends on R4 vectors landing in the Go port.
- **Status:** CODE SHIPPED 2026-09-01 (fork merge 169073c): warning on
  all six gather consumers (host wording verbatim, operator-approved
  screenshots), spec GREEN after 3 R0 rounds + whole-diff 1C fold
  (census-marker premise gap -> F-447 in mnemonic-engrave). REMAINING:
  the on-device flash+tap acceptance (operator; four NDEF tags +
  procedure committed at mnemonic-engrave design/journeys/csid-tags/).
  Close fully when the operator records the tap outcomes.
  **Tier:** `ux` / fork leg.

### `mk-decode-silent-correction-reporting` — decode corrects engraving damage without a word

- **Surfaced:** 2026-08-31, measured during the chunk_set_id walk
  (step 4): one flipped character in a chunk; `mk decode` returned the
  intact card with NO note or count; only `mk repair` names the
  correction ("1 correction at position 6: 'x' -> 'p'"). Same class as
  the mt "error-budget consumed silently" lesson — a plate near its
  correction limit passes as pristine.
- **What:** surface correction counts on the decode/verify paths (form
  TBD — likely a stderr note with per-chunk counts, echoing mk repair's
  report), so budget consumption is visible before it is exhausted.
- **Owning phase:** post-cycle burndown of the chunk_set_id cycle
  (operator ruling W12, paired with the device leg).
- **Status:** DONE 2026-08-31 — mk decode/verify emit a per-chunk
  correction-count stderr note naming the t=4 ceiling (merge on main;
  impl report design/agent-reports/impl-mk-decode-correction.md).
  **Tier:** `diagnostics` / mk-cli.

### `bughunt-mk-csid-warning-same-flags` — csid mismatch warning should say "with the same flags" (`deferred-minor`)

- **Surfaced:** 2026-11-02, `design/agent-reports/fix-review-r1-mk.md` finding M1 (FIX_bughunt_mk review r1, 0C/0I).
- **Where:** `crates/mk-cli/src/cmd/mod.rs` l.130-136 (the csid mismatch warning; me-cli `csid_warn.rs` carries the same text).
- **What:** the warning says "run mk encode again without --chunk-set-id". Followed literally after bug-hunt fix #1 without repeating the fingerprint flag, it exits 64 "pass --origin-fingerprint <hex> or --privacy-preserving explicitly". It fails closed with a named refusal and no printed command fails as printed; before #1 the same re-mint silently dropped the fingerprint. The warning could say "with the same flags".
- **Why deferred:** Minor; fails closed.
- **Status:** `deferred-minor`. **Owner:** mk toolkit migration of the encode advice, or the next mk-cli text change. **Tier:** `v1+`.

### `bughunt-mk-gui-encode-fingerprint-pair` — mnemonic-gui encode form and GUI manual still treat the fingerprint pair as optional (`deferred-minor`)

- **Surfaced:** 2026-11-02, `design/agent-reports/grade-bughunt-mk.md` §5 (first bullet) merged with `design/agent-reports/fix-review-r1-mk.md` finding M2.
- **Where:** mnemonic-gui `src/schema/mk.rs` (encode form); toolkit `docs/manual-gui/src/70-mk/73-encode.md` l.95-110.
- **What:** the encode form lets a user submit neither fingerprint flag; after the fix that gets exit 64 (fails closed). Make the pair a required choice. The GUI manual page still calls `--origin-fingerprint` "Optional" and says omitting both flags yields `origin_fingerprint = None`, which is false after fix #1 (not listed in FIX §8).
- **Why deferred:** not gating; fails closed (exit 64, named refusal).
- **Status:** `deferred-minor`. **Owner:** mnemonic-gui next schema sync (fix the manual page with it). **Tier:** `cross-repo`.

### `bughunt-mk-stdout-grouping-location` — where do the grouped mk1 copies and group-size lines go when stdout is piped (ownerless)

- **Surfaced:** 2026-11-02, `design/agent-reports/grade-bughunt-mk.md` §5 (second bullet; noted, not graded).
- **What:** when stdout was piped, the grouped `mk1qp 22l3p ...` copies and `group size/separator` lines appeared on the terminal (not on stdout). The triage §4 says they are on stdout. Recon should settle where they go.
- **Status:** open, ownerless. **Owner:** end-of-bughunt batch. **Tier:** `v1+`.

### `bughunt-mk-changelog-breaking` — mk-cli CHANGELOG lacks BREAKING entries for the bug-hunt refusals (`deferred-minor`)

- **Surfaced:** 2026-11-02, `design/agent-reports/whole-diff-mk-bughunt-s1.md` M1.
- **Where:** `crates/mk-cli/CHANGELOG.md` `[Unreleased]`.
- **What:** no BREAKING entry for the new exit-64 single-card encode refusal (neither `--origin-fingerprint` nor `--privacy-preserving`) or the 1000000 `mk address` count/range cap. Both fail closed; documentation only.
- **Status:** `deferred-minor`. **Owner:** next mk-cli release prep. **Tier:** `v1+`.

### `bughunt-mk-whole-diff-nits` — test pins from whole-diff s2 (ownerless)

- **Surfaced:** 2026-11-02, `design/agent-reports/whole-diff-mk-bughunt-s2.md` N2, N3.
- **What:** N2: no mk-codec test pins that `decode_string` accepts an all-uppercase valid card (only `cli_repair repair_uppercase_input_emits_redecodeable_lowercase` catches a `to_string()` mutant); suggested `assert!(decode_string(&strings[0].to_uppercase()).is_ok());` in `crates/mk-codec/tests/bughunt.rs` (not run). N3: a non-ASCII separator yields `InvalidHrp` carrying the whole string; fails closed, no spec text pins it.
- **Status:** open, ownerless. **Owner:** end-of-bughunt batch. **Tier:** `v1+`.

### `bughunt-mk-03-split-success-half` — exact-1,000,000 success half of bughunt_mk_03 skipped off Linux (`deferred-minor`)

- **Source:** `design/agent-reports/review-ci-portability-mk.md` M1.
- **What:** the Linux-only gate on `bughunt_mk_03_address_huge_count_is_usage_error` also skips its exact-1,000,000 success half on macOS/Windows; only the refusal loop needs `timeout`/`ulimit -v`. Split that half into an ungated test (~30 s per OS).
- **Status:** `deferred-minor`. **Owner:** next mk-cli test touch. **Tier:** `v1+`.

### `mk-output-sink-fix-r1-m1-changelog-help-version` — the FIX CHANGELOG line says `--help`/`--version` panicked (exit 101); the base exited 0 with the output lost (`deferred-minor`)

- **Surfaced:** coordinator `agent-reports/review-fix-mk-output-sink-r1.md` M1.
- **Where:** `design/FIX_mk_output_sink.md` L39 and the CHANGELOG diff (L125 at head 00c98c97).
- **What:** "Every verb and `--help`/`--version` wrote with `println!`, which panicked (exit 101 ...)" is false of 0.14.0 for `--help`/`--version`: the base gives exit 0 with the output lost (`e.print().ok()`), and `gen-man` and `vectors --out` write nothing to stdout. Suggested: "Every verb that prints wrote with `println!`, which panicked (exit 101, \"failed printing to stdout\") on a full disk or `> /dev/full`, and `--help`/`--version` exited 0 with the output lost." The diff must be re-hashed.
- **Why deferred:** a Minor of the R1 review, filed and not fixed.
- **Status:** `deferred-minor`. **Owner:** `mk-output-sink-followups`. **Tier:** `v1+`.

### `mk-output-sink-fix-r1-m2-companion-line-stale` — the `mk-output-sink` entry's Companions line is stale (`deferred-minor`)

- **Surfaced:** coordinator `agent-reports/review-fix-mk-output-sink-r1.md` M2.
- **Where:** `design/FIX_mk_output_sink.md` L380 (the `mk-output-sink` entry).
- **What:** "**Companions:** the same rule for ms and md, after their triage (coordinator brief)" is stale: ms has `ms-output-sink` and md has `fix/md-output-sink`; the file and CLAUDE.md use the singular `Companion:`. Suggested: "- **Companion:** toolkit `design/FOLLOWUPS.md::mk-manual-when-stdout-fails` (FIX section 8, S1 ruled). The same rule: mnemonic-secret `design/FOLLOWUPS.md::ms-output-sink`, descriptor-mnemonic `md-output-sink`."
- **Why deferred:** a Minor of the R1 review, filed and not fixed.
- **Status:** `deferred-minor`. **Owner:** `mk-output-sink-followups`. **Tier:** `v1+`.

### `mk-output-sink-fix-r1-m3-codec-doc-comment-entry-form` — the `mk-codec-doc-comment-exit` entry has a wrong id, plain fields, an unknown tier and an ambiguous owner (`deferred-minor`)

- **Surfaced:** coordinator `agent-reports/review-fix-mk-output-sink-r1.md` M3.
- **Where:** `design/FIX_mk_output_sink.md` L390-396 (`mk-codec-doc-comment-exit`).
- **What:** the id says mk-codec but the comment is in mk-cli `error.rs:22`; the fields are not bold, unlike the FOLLOWUPS.md template; `Tier: mk` is in no tier vocabulary; "Owner: the next mk-cli cycle" reads as 0.15.0-dev, the cycle this PR opens. Suggested: id `mk-cli-codec-doc-comment-exit`, bold fields, "**Owner:** the first mk-cli change after this one that touches `error.rs`. **Tier:** `v1+`."
- **Why deferred:** a Minor of the R1 review, filed and not fixed.
- **Status:** `deferred-minor`. **Owner:** `mk-output-sink-followups`. **Tier:** `v1+`.

### `mk-output-sink-fix-r1-m4-manual-entry-progress-note` — "`mk-manual-exit-table-0-14` is being filed" is a progress note about an entry that does not exist (`deferred-minor`)

- **Surfaced:** coordinator `agent-reports/review-fix-mk-output-sink-r1.md` M4.
- **Where:** `design/FIX_mk_output_sink.md` L715 (L710 cites toolkit 47baf6f2; the cite holds at f1388e8c).
- **What:** the toolkit entry does not exist at toolkit f1388e8c, and the line will go stale. Drop "is being filed", or name who files it.
- **Why deferred:** a Minor of the R1 review, filed and not fixed.
- **Status:** `deferred-minor`. **Owner:** `mk-output-sink-followups`. **Tier:** `v1+`.

### `mk-output-sink-fix-r1-m5-scan-row-gated-linux` — `only_out_rs_names_stdout`, a pure source scan, does not run off Linux (`deferred-minor`)

- **Surfaced:** coordinator `agent-reports/review-fix-mk-output-sink-r1.md` M5.
- **Where:** `crates/mk-cli/tests/output_errors.rs` (rows block).
- **What:** the whole file is `cfg(target_os = "linux")`, so the scan does not run on the macOS or Windows legs. Gate the file per test instead, leaving the scan ungated.
- **Why deferred:** a Minor of the R1 review, filed and not fixed.
- **Status:** `deferred-minor`. **Owner:** `mk-output-sink-followups`. **Tier:** `v1+`.

### `mk-output-sink-fix-r1-n1-release-yml-sigpipe-comment` — a `release.yml` comment says `--help` dies of SIGPIPE, false once the fix lands (`deferred-minor`)

- **Surfaced:** coordinator `agent-reports/review-fix-mk-output-sink-r1.md` N1.
- **Where:** `.github/workflows/release.yml` L225-227.
- **What:** the comment "the still-writing `--help` dies of SIGPIPE" will be false once this lands. The code is still right; fix it when `.github/` is next touched.
- **Why deferred:** a Nit of the R1 review, filed and not fixed.
- **Status:** `deferred-minor`. **Owner:** `mk-output-sink-followups`. **Tier:** `v1+`.

### `mk-output-sink-fix-r1-n2-section8-version-missing` — section 8's sentence "from a verb or `--help`" leaves out `--version` (`deferred-minor`)

- **Surfaced:** coordinator `agent-reports/review-fix-mk-output-sink-r1.md` N2.
- **Where:** `design/FIX_mk_output_sink.md` section 8.
- **What:** `--version` behaves the same as `--help` (matrix).
- **Why deferred:** a Nit of the R1 review, filed and not fixed.
- **Status:** `deferred-minor`. **Owner:** `mk-output-sink-followups`. **Tier:** `v1+`.

### `mk-output-sink-fix-r1-n3-closed-fd1-not-stated` — `>&-` (a closed fd 1) is not stated anywhere (`deferred-minor`)

- **Surfaced:** coordinator `agent-reports/review-fix-mk-output-sink-r1.md` N3.
- **Where:** `design/FIX_mk_output_sink.md` (matrix b3).
- **What:** Rust's runtime reopens a closed fd 1 on `/dev/null`, so every verb exits 0 with the output gone. No write error is visible, so the rule cannot reach it; the document does not say so.
- **Why deferred:** a Nit of the R1 review, filed and not fixed.
- **Status:** `deferred-minor`. **Owner:** `mk-output-sink-followups`. **Tier:** `v1+`.

### `mk-output-sink-fix-r1-n4-gen-mk-vectors-eprintln` — `gen_mk_vectors.rs` uses std `eprintln!` (`deferred-minor`)

- **Surfaced:** coordinator `agent-reports/review-fix-mk-output-sink-r1.md` N4.
- **Where:** `crates/mk-codec/src/bin/gen_mk_vectors.rs` L1435, L1454.
- **What:** a dev binary, not `mk`, so out of scope of the rule; recorded.
- **Why deferred:** a Nit of the R1 review, filed and not fixed.
- **Status:** `deferred-minor`. **Owner:** `mk-output-sink-followups`. **Tier:** `v1+`.

### `mk-output-sink-fix-r1-n5-scan-misses-raw-stdout` — `only_out_rs_names_stdout` matches `stdout(` only (`deferred-minor`)

- **Surfaced:** coordinator `agent-reports/review-fix-mk-output-sink-r1.md` N5.
- **Where:** `crates/mk-cli/tests/output_errors.rs` `only_out_rs_names_stdout`.
- **What:** `libc::write(1, ...)` or a `let f = std::io::stdout;` binding would slip past the scan (theoretical).
- **Why deferred:** a Nit of the R1 review, filed and not fixed.
- **Status:** `deferred-minor`. **Owner:** `mk-output-sink-followups`. **Tier:** `v1+`.

### `mk-output-sink-wd-m1-flush-unpinned` — the `flush` in `stdout_write` is pinned by no row (`deferred-minor`)

- **Surfaced:** 2026-11-13, coordinator `agent-reports/whole-diff-mk-output-sink-s2.md` M1.
- **Where:** `crates/mk-cli/src/out.rs` `stdout_write` (`o.write_fmt(args).and_then(|()| o.flush())`).
- **What:** removing the `flush` passes all rows. Equivalent today: every mk stdout write ends in a newline, so std's LineWriter flushes at the write and the error surfaces there. It matters only for a future `print!` without a newline (its error would be dropped at exit, output lost with exit 0). No row can kill it without a verb that prints a partial line.
- **Why deferred:** a Minor of the whole-diff review, filed and not fixed.
- **Status:** `deferred-minor`. **Owner:** `mk-output-sink-followups`. **Tier:** `v1+`.

### `mk-output-sink-wd-m2-closed-early-return-unpinned` — the `CLOSED` early return in `stdout_write` is pinned by no row (`deferred-minor`)

- **Surfaced:** 2026-11-13, coordinator `agent-reports/whole-diff-mk-output-sink-s2.md` M2.
- **Where:** `crates/mk-cli/src/out.rs` `stdout_write` (the `CLOSED` check) and its doc comment "after the first failure, writes nothing".
- **What:** removing the early return passes all rows. After the first failure every later write fails the same way (EPIPE, or ENOSPC on `/dev/full`) and `WRITE_ERROR` is a `OnceLock` (first wins), so nothing observable differs; the doc comment is true only because of the early return.
- **Why deferred:** a Minor of the whole-diff review, filed and not fixed.
- **Status:** `deferred-minor`. **Owner:** `mk-output-sink-followups`. **Tier:** `v1+`.

### `mk-output-sink-wd-m3-sigxfsz-file-size-limit` — a stdout file over `ulimit -f` kills mk with SIGXFSZ (exit 153) (`deferred-minor`)

- **Surfaced:** 2026-11-13, coordinator `agent-reports/whole-diff-ms-output-sink-s1.md` M-2 (found for ms; run for mk at head e6d533f4 plus the access-mode fix: `ulimit -f 1; target/debug/mk gui-schema > file` exits 153 with 512 bytes written).
- **Where:** process start of `crates/mk-cli/src/main.rs`.
- **What:** a stdout file over the `ulimit -f` limit kills mk by signal (exit 153). It fails closed (non-zero). With SIGXFSZ ignored the write error would reach the sink as `mk: cannot write the output: File too large (os error 27)` (exit 1; seen for the FIX document's own run). Possible change: ignore SIGXFSZ at start so a file-size limit is a write error like the others.
- **Why deferred:** a Minor outside the diff, filed and not fixed.
- **Status:** `deferred-minor`. **Owner:** `mk-output-sink-followups`. **Tier:** `v1+`.

### `mk-output-sink-wd-n1-advisory-after-failed-stdout` — the stderr note "stdout is watch-only" still prints after stdout failed (`deferred-minor`)

- **Surfaced:** 2026-11-13, coordinator `agent-reports/whole-diff-mk-output-sink-s1.md` Nits N1.
- **Where:** `crates/mk-cli/src/cmd/address.rs:134` and every verb's `emit_output_class_advisory` call.
- **What:** the note `note: stdout is watch-only — public keys only, cannot spend` prints after stdout failed or its reader left (`> /dev/full`, `| head -c1`, `1<ro.txt`), where nothing or a prefix reached stdout; the base died first in the first two. Harmless (a class description; the `cannot write` line follows).
- **Why deferred:** a Nit of the whole-diff review, filed and not fixed.
- **Status:** `deferred-minor`. **Owner:** `mk-output-sink-followups`. **Tier:** `v1+`.

### `vendor-freshness-shared` — one shared vendor-freshness gate for five repos

- **Spec:** mnemonic-toolkit `design/SPEC_vendor_freshness_shared.md`.
- **Status:** resolved -- shipped by this PR
- Companion: mnemonic-toolkit design/FOLLOWUPS.md::vendor-freshness-shared

### `mk-output-sink` — a stdout that cannot take the output panicked (exit 101) in every mk verb

- **Surfaced:** 2026-11-13, crash sweep; graded in coordinator `agent-reports/grade-mk-crash-sweep-1.md` Q1 (F1, Important) and Q4 (the family rule).
- **Spec:** `design/FIX_mk_output_sink.md`.
- **What:** `println!` panicked on a full disk or `> /dev/full`, and a closed pipe killed the process with SIGPIPE (141) on unix and panicked on Windows. Now one write path (`src/out.rs`) stops the output on a write error; a closed reader leaves the verb's own exit code; any other error prints `mk: cannot write the output: <error>` and exits 1 (a failing code is kept).
- **Status:** resolved -- shipped by this PR
- **Companions:** the same rule for ms and md, after their triage (coordinator brief); the toolkit manual sentence in `44-mk-cli.md`, toolkit `design/FOLLOWUPS.md::mk-manual-when-stdout-fails` (see the FIX document, section 8 and S1, ruled).

### `crash-sweep-mk-address-json-memory` — `mk address --json` at the 1,000,000 cap peaks at 3.5 GB (`deferred-minor`)

- **Surfaced:** 2026-11-13, crash sweep (architect `agent-reports/architect-crash-sweep-exit-sets.md` Q5); graded in coordinator `agent-reports/grade-mk-crash-sweep-1.md` Q3.
- **Where:** `crates/mk-cli/src/cmd/address.rs:256-290` (`emit_text`, `emit_json` take every row at once); the cap's doc comment `address.rs:200-202` and `tests/bughunt.rs:85-89` ("never a multi-gigabyte allocation").
- **What:** every row is built before any is printed; in `--json` each becomes a `serde_json::Value` map, about 21 times the output size. Measured (debug, bip84 card): `--count 1000000 --json` 1,765 MB peak, 81.9 MB stdout; `--range 0,999999 --chain both --json` 3,522 MB peak, 163.8 MB stdout, 62.9 s; the latter under `prlimit --as=2G` aborts after 59.8 s (rc 134, no stdout, stderr only "memory allocation of 632 bytes failed"). Text mode also collects (100 MB at 1,000,000). Fails closed (no output, no wrong data); needs a near-cap `--json` request and a machine with less free memory than about 1.8 GB per million rows.
- **Measured, p2tr (grade-md-mk-remedies §9, 2026-11-13):** `mk address` 1,000,000 rows, `--chain both`, p2tr, `--json`: 119 s, 3,650 MB peak. Same cause (every row collected first) and same class; Minor, deferred to the address migration.
- **Owed:** the toolkit's `address` (the migration, verb placement 2026-11-01) writes each row as it is derived, text and JSON alike (the JSON envelope's `addresses` array streamed), with the cap's doc comment true. RED row: `address --range 0,999999 --chain both --json` under `prlimit --as=1G` exits 0 with 2,000,000 rows; it fails on the mk 2fc367c5 code (rc 134, measured at 2G).
- **Status:** `deferred-minor`. **Owner:** the `address` move to the toolkit. **Tier:** `v1+`.

### `mk-codec-doc-comment-exit` — `CliError::Codec` doc comment says exit 2; the arm returns 1 (architect 2026-11-13)

- Surfaced: coordinator `agent-reports/architect-crash-sweep-exit-sets.md` Q4 E5.
- What: `crates/mk-cli/src/error.rs` L22 "Exit 2 (or 3 for `UnsupportedVersion`)" -> "Exit 1 (or 3 for `UnsupportedVersion`); `mk repair` exits 2 from its own bypass". `exit_code` L126 is 1 since 0.14.0.
- Owner: the next mk-cli cycle.

### `policy-id-stub-256-refused` — 256 or more policy id stubs are refused with "policy_id_stub_count must be >= 1" (`deferred-minor`)

- Surfaced: 2026-11-13, coordinator `agent-reports/grade-md-mk-remedies.md` §7 candidate 1 (Minor, confirmed).
- What: 255 stubs give rc 0, 256 give rc 1 with "policy_id_stub_count must be >= 1". The refusal fails closed and names the field. Needs 256+ policies on one key and a bulk input. The fix is not cheap at the codec: the string is in the v0.1 vector corpus (`v0.1.json:616`, `gen_mk_vectors.rs:813`).
- Owed (CLI side, for later): refuse earlier with `at most 255 policy ids fit on one mk1 card (--policy-id-stub and --from-md1 together); got {n}`, exit 64.
- Status: `deferred-minor`.

### `mk-mutants-audit-owed` — one cargo-mutants audit of mk-codec and mk-cli is owed (grade STOP 2)

- Surfaced: 2026-11-13, coordinator `agent-reports/grade-md-mk-remedies.md` §8 STOP 2.
- What: one cargo-mutants audit of mk-codec and mk-cli, dispatched on its own after the mk remedies job. It does not gate that job.
- Status: `open`.

### `mk-remedies-review-minors` — Minors and Nits of the mk-remedies diff review (`deferred-minor`)

- Surfaced: 2026-11-13, coordinator `agent-reports/review-mk-remedies-diff.md` (0 C / 1 I / 2 M / 2 N; the Important, I-1, is fixed on this branch).
- M-1: `design/SPEC_mk_derive_address.md` §6 Non-goals still reads "`mk address` refuses multisig-path cards (descriptor tooling's job)"; reword to name the route, "(use `md address <MD1>... --from-mk1-file FILE`)".
- M-2: the mutation gate on this change tested nothing viable (1 mutant, unviable; cargo-mutants never edits the words of a string). The advisory text is covered by the row `multisig_advisory_prints_the_md_address_route` (three plants caught) and by the reviewer's executed table, not by the gate.
- N-1: the entries `policy-id-stub-256-refused` and `mk-mutants-audit-owed` have no Owner or Tier line.
- N-2: the advisory does not say how a policy card of several md1 strings is pasted (unquoted, space-separated).
- Owner: the next mk-cli cycle.
- Status: `deferred-minor`.

### `mk-chunk-set-id-bundle-stamped` — the chunk-set-id warning fires on every card `mnemonic bundle` makes (Important; toolkit FU1 companion)

- Surfaced: toolkit design/agent-reports/architect-pins-md-0.20.6-mk-0.15.0-stops.md S4/FU1; graded 2026-11-14, coordinator agent-reports/grade-mk-chunk-set-id-bundle.md.
- Where: crates/mk-cli/src/cmd/mod.rs:128-150 and its callers (decode, inspect, verify text+stdout, derive, address, repair blessed path).
- What: the toolkit stamps each mk1 card with the leading 20 bits of its first policy_id_stub XOR the cosigner slot (bip :327); slots run 0..=31 (md1 caps keys at 32; a 32-key descriptor bundle mints slot 31). mk warns on every such card and advises a re-mint; a re-minted `--md1-form template` card then fails `verify-bundle` mk1_template_stub_bind (rc 4). Fix: no warning when `declared ^ top20(stubs[0]) < 32` silent (Option A, Brian 2026-11-14); `mk verify --json` gains `chunk_set_id.bundle_stamped`. Fix texts and RED rows: the grade report.
- Companion: descriptor-mnemonic md-cli seat_notes (seat/input.rs:605) needs the same predicate (its own FOLLOWUPS entry).
- Status: `fixed in this PR`. Tier: `cross-repo`. Owner: the next mk-cli release; the next toolkit mk pin waits for it.

### `mk-csid-bundle-review-minors` — Minor and Nits from the whole-diff review of mk#26

- Surfaced: 2026-11-14, design/agent-reports/review-mk-csid-bundle-stamped.md (M1, N1-N3).
- What: M1 (Minor): `crates/mk-cli/src/cmd/mod.rs:149` "only the FIRST stub counts" is untested (`.first()` -> `.last()` passes 208/208); add a 2-stub multi-chunk card stamped from stub A's top 20 XOR 3 asserting silent, and one stamped from stub B's top 20 asserting the warning. N1 (Nit): the no-stub `return false` branch is unreachable from a decodable card (mk-codec rejects empty stubs); keep as defensive. N2 (Nit): SPEC contract 2 (~:138) exception clause reads as if the bold "one warning per mismatching group" were the silent case; end the exception with a full stop and start "On any other mismatch: **one warning per mismatching group, ...**". N3 (Nit): BIP note "SHOULD NOT warn" could read "MAY omit the warning"; not required.
- Owner: the next mk-cli cycle.
- Status: `deferred-minor`. Tier: `ownerless`.
- [mk-record-admission-mirrored-in-md] status=open grade=M kind=tooling owner=none filed=2026-11-22 refs=md-decompose-mk-admission-mirror repo=mk :: A change to mk-cli parse_key_record (keyfile.rs) or the provable-fingerprint loop (cmd/encode.rs) updates md-cli decompose's route-2 mirror in lockstep.
- [mk-fix-gui-separators-dropdown-lockstep] status=owed-to-build grade=I kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-single-print-r3.md#i-1 :: mk FIX 8a-ter deletes the hyphen/comma manual sections but 8b keeps SEPARATORS = space,hyphen,comma in mnemonic-gui mk.rs:15, so check_outline_coverage fails (expects 3 bullets, got 1); cut SEPARATORS to space, delete lines 75-85 not 75-86, and drop the stale line 60-62 sentence.
- [mk-channels-stale-engraving-card-comments] status=open grade=N kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-single-print-r2.md :: mk-cli tests/channels.rs:197,402 and src/cmd/mod.rs:370 comments still describe a stderr engraving card that the single-print change removes.
- [mk-single-print-stale-card-comments] status=open grade=M kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-single-print-mk-s1.md#m-1 refs=mk-channels-stale-engraving-card-comments :: Stale comments about the removed engraving card: crates/mk-cli/src/cmd/mod.rs:370 "from the engraving card" (the FIX edited the six --in help lines only), and crates/mk-cli/tests/channels.rs:197 ("stderr engraving card ... unchanged") and :402 ("from the engraving card"); covers review-single-print-mk-s1.md M-1 and M-2, same defect as the existing id (filed grade N).
- [mk-format-unit-separator-keywords-weak] status=open grade=M kind=test owner=none filed=2026-11-22 src=coordinator/agent-reports/fold-mk28-i1.md#open-items :: format.rs unit test retired_separator_keywords_name_their_replacement (about line 114) still asserts only contains("space"); the same tightening applied to the channels row applies there, left open because the fold brief said not to touch format.rs.
- [mkc17-verify-order-row] status=open grade=M kind=test owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-mkc-keycard-validation-r1.md#M-4 repo=mnemonic-key :: no row pins mk verify validate-before-expected-* precedence
- [mkc17-fix-counts-nits] status=open grade=N kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-mkc-keycard-validation-r1.md#N-1 repo=mnemonic-key :: FIX section 3.1 and 3.3 "two" cases or bullets lists three
- [mkc17-ruled-id-cells] status=open grade=N kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-mkc-keycard-validation-r1.md#N-2 repo=mnemonic-key :: T5 and T7 id cells carry "(RULED)"
- [mkc17-manual-anchor] status=open grade=N kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-mkc-keycard-validation-r1.md#N-3 repo=mnemonic-key :: FIX section 5.6 manual anchor :52-53 is :50-51
- [mkc17-lock-check-order] status=open grade=M kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mkc17-r2.md#M-1 repo=mnemonic-key :: FIX section 3.7 lock-diff check names the mk-cli bump that section 4.6 makes later; check after both bumps and re-run cargo update
- [mkc17-validate-doc-depth1] status=open grade=M kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mkc17-r2.md#M-2 repo=mnemonic-key :: FIX section 3.3 validate and canonical_payload_bytes rustdoc and section 4.5 comment say depth-0 key rules only, but validate also applies the depth-1 rule
- [mkc17-compat-escape] status=open grade=M kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mkc17-r2.md#M-3 repo=mnemonic-key :: FIX section 3.8 Compatibility bullet carries backslash-escaped backticks outside a code span
- [mk-address-oracle-chain-position-unchecked] status=open grade=N kind=test owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B039.md :: cli_address_bip_vectors.rs:125-133 asserts BIP-84 vectors with addrs.contains(..), so a receive/change chain swap in mk address still passes.
- [mk-address-count-zero-silent] status=open grade=N kind=ux owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B040.md :: mk address --count 0 prints nothing and exits 0 (address.rs:230-235); only counts above 1,000,000 are refused.
- [sweep1123-mk-keys-contradictory-origin] status=open grade=M kind=input owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B020.md repo=mnemonic-key :: mk encode --keys without a keyed policy may still mint two cards for one origin with different xpubs, or one xpub under two origins; fp is not checked against a depth-0/1 xpub and `[fp/]` gives an empty path (keyed-policy arm fixed, encode.rs:337-358; the rest not run).
- [mk-line-break-arms-untested] status=open grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/review-mk33.md#m1 repo=mnemonic-key :: The U+000B, U+000C and U+2029 arms of refuse_line_encoding (crates/mk-cli/src/keyfile.rs, the Break arms) have no test; deleting each left 19/19 green. Add a test looping over the five characters (VT, FF, U+0085, U+2028, U+2029) for both the key reader and the md1 reader, asserting exit 64 and the character name, using the existing klb/slb helpers.
- [mk-trailing-cr-text-nothing-follows] status=open grade=M kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/review-mk33.md#m2 repo=mnemonic-key :: For a CR as the last character, T-KCR/T-SCR say the text after the CR would be read as part of line N and a key record after it could be lost, but nothing follows; the remedy is still right. No change needed unless the architect wants a variant text for the trailing-CR case.
- [mk-refuse-line-encoding-rustdoc-wrap] status=open grade=N kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/review-mk33.md#n1 repo=mnemonic-key :: The keyfile.rs rustdoc for refuse_line_encoding has uneven line wrapping (cosmetic).
- [alpha-ci-m1-mk] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m1 repo=mk :: concurrency group text deviates from the ruling's ${{ github.workflow }}-${{ github.ref }}; many groups use github.run_id so they never cancel on a re-push (harmless; rw/mr/tk push-vs-schedule cases were fixed under I2).
- [alpha-ci-m3-mk] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m3 repo=mk :: cron table not matched: fuzz is 23 7; confirm intended.
- [alpha-ci-m6-mk] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m6 repo=mk :: bitcoind-differential, cross-tool and fuzz workflows on a default-branch push start a run whose every job is skipped (cosmetic run noise).
- [alpha-ci-m7-mk] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m7 repo=mk :: fuzz-smoke smoke job has a redundant if (schedule || dispatch) && (schedule || (dispatch && full)), equivalent to the plain gate; simplify.
- [sweep1123-mk-keys-contradictory-origin] status=closed@56a11a9fef4d71df19f7b522d7f45376fd452ca0 grade=M kind=input owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B020.md repo=mnemonic-key :: mk encode --keys without a keyed policy may still mint two cards for one origin with different xpubs, or one xpub under two origins; fp is not checked against a depth-0/1 xpub and `[fp/]` gives an empty path (keyed-policy arm fixed, encode.rs:337-358; the rest not run). (2026-11-24: closed, all three parts done: keyfile.rs read_key_records calls check_record_set for every --keys read, keyed or not, from 56a11a9; encode.rs:261-300 checks the fp against a depth-0/1 xpub; `[fp/]` is deliberate master-path syntax, keyfile.rs fmt_origin doc and tests/keys_batch.rs.)
- [alpha-ci-m3-mk] status=wontfix@architect-followups-decisions-1124 grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m3 repo=mk :: cron table not matched: fuzz is 23 7; confirm intended. (2026-11-24: intended: fuzz 23 7 (21786dc) predates the ruling, which adds a cron only to a file with none)
- [mk-trailing-cr-text-nothing-follows] status=wontfix@architect-followups-decisions-1124 grade=M kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/review-mk33.md#m2 repo=mnemonic-key :: For a CR as the last character, T-KCR/T-SCR say the text after the CR would be read as part of line N and a key record after it could be lost, but nothing follows; the remedy is still right. No change needed unless the architect wants a variant text for the trailing-CR case. (2026-11-24: the text is conditional and its remedy is right; a fourth variant adds text and a test for no holder gain)
- [bh-mk-m1-encode-path-count-wrap] status=open grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m1 :: pub bytecode::encode_path writes components.len() as u8 unchecked (path.rs:92), so 256 components encode as fe 00 and decode as the empty path; the encoder guards it (encode.rs:66), but the raw helper does not. Return Result or make it pub(crate).
- [bh-mk-m2-reassemble-mixed-version] status=open grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m2 :: reassemble_from_chunks ignores each fragment's version (chunk.rs:233), so a hand-mutated fragment set of mixed versions reassembles; refuse a version that differs from chunk 0.
- [bh-mk-m3-encode-5bit-symbol-range] status=open grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m3 :: encode_5bit_to_string indexes ALPHABET with an unchecked symbol (bch.rs:564), so a symbol of 32 or more panics; refuse it with an Error.
- [total-chunks-underflow-internal] status=open grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m4 :: StringLayerHeader::to_5bit_symbols computes (total_chunks - 1) (header.rs:89): total_chunks 0 panics in dev and wraps to a 32-chunk wire field in release; use checked_sub and return Result (2026-11-24: converted from the old-format [obs] line; regraded M).
- [policy-id-stub-256-refused] status=open grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m5 :: 256 or more policy id stubs are refused with "policy_id_stub_count must be >= 1" (encode.rs:51, error.rs:116); name the upper bound (2026-11-24: converted from the old-format deferred-minor line; regraded M).
- [bh-mk-m6-code-variant-first-string] status=open grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m6 :: mk decode code_variant labels the whole set by its first input string (decode.rs:51-54), so a chunked set whose last chunk is regular gives long or regular depending on input order; report mixed or per-chunk.
- [bh-mk-m7-repair-preamble-not-reingested] status=open grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m7 :: mk repair text output starts with "# Repair report" lines (repair.rs:544-558) that mk read verbs refuse as mixed case (no # skip in push_stripped_lines, mod.rs:475); skip # lines or print the report on stderr.
- [bh-mk-m8-chunk-set-id-forever-wording] status=open grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m8 :: the mk encode --chunk-set-id warning says every conforming decoder warns forever (encode.rs:671-673), but mk read verbs stay silent when the pin is the bundle id (mod.rs:163-175); wording decision pending.
- [bh-mk-m9-correction-note-input-order] status=open grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m9 :: the BCH correction note and mk repair report number chunks by input order (mod.rs:218, repair.rs:170), so out-of-order input names the wrong plate chunk; use the header chunk_index or say "string i as given".
- [bh-mk-m10-gui-schema-in-vs-required] status=open grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m10 :: mk gui-schema lists encode --in as optional while forcing --xpub and --origin-path required (gui_schema.rs:126), a combination the CLI refuses (encode.rs:147-171); mnemonic-gui hides it with its own conditional; emit the exclusion in the schema.
- [bh-mk-m11-api-doc-fingerprint-label] status=open grade=M kind=docs owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m11 :: docs/MK_CODEC_RUST_API.md:77 prints card.origin_fingerprint under the label "xpub fingerprint"; relabel it as the origin (master) fingerprint (rides F-F with bh-mk-I14).
- [bh-mk-i7-in-dash] status=open grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#i7 :: mk decode/address/derive --in - reads a file named - (mod.rs:441), while encode --in/--keys - read stdin (keyfile.rs:114); align after Q3.
- [bh-mk-i17-fuzz-lock-stale] status=open grade=M kind=supply owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#i17 :: fuzz/Cargo.lock pins mk-codec 0.4.2 (crate is 0.6.0) and fuzz-smoke.yml:81,:118 run without --locked, so fuzz dependencies float in CI; refresh the lock and add --locked (rides F-G).
- [mk-outw-other-state-row] status=open grade=N kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-mk39.md#proposed repo=mk :: Add a row for R3's "other" state (`mk encode --out DIR` prints the line with no state sentence); plant m10 (the `_` arm always saying "is unchanged") survives all 28 rows, and the second look (plant m1) is equivalent on io-lib 0.1.3.
- [mk-outw-fix-doc-truncation-stale] status=open grade=M kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-mk39.md#m2 repo=mk :: the FIX text (lines 54-58, 107, 175, 199) states that --out /dev/stdout truncates the regular file as fact, measured only on io-lib 0.1.2; io-lib 0.1.3 does not truncate (also engrave line engrave-iolib-stdio-alias-truncates is stale: close or limit to 0.1.2).
- [mk-outw-changelog-process-text] status=open grade=M kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-mk39.md#m3 repo=mk :: mk-cli CHANGELOG first new bullet says "(mnemonic-io-lib 0.1.3; the FIX document says 0.1.2)"; reword to "(mnemonic-io-lib 0.1.3)" and add a one-line 0.1.3 override note at FIX line 18.
- [mk-outw-first-input-row] status=open grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-mk39.md#m4 repo=mk :: the "first matching input is named" rule (R2, order --in, --keys, --from-md1-set) has no row; add `mk encode --in keys --from-md1-set keys --out keys` expecting `--out keys is the same file as --in keys` (verify before adding).
- [mk-outw-dev-null-refused] status=open grade=N kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-mk39.md#n2 repo=mk :: --out /dev/null and /dev/full exit 1 with "Operation not permitted (os error 1)" on io-lib 0.1.3; the FIX R1 list does not mention device names other than the standard streams (pre-existing).
- [mk-outw-cargo-toml-width] status=open grade=N kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-mk39.md#n3 repo=mk :: mk-cli Cargo.toml mnemonic-io-lib comment lines are reflowed over 80 columns; cosmetic.
- [mk-outw-x2-json-wording] status=open grade=N kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-mk39.md#n1 repo=mk :: X2 says "the card would go into the file mk reads its input from" also for `--json --out G >>keys`, where stdout carries the JSON (containing the card), not the card; accurate enough, left as the FIX has it.
- [mk-outw-gate-pins-count] status=open grade=N kind=tooling owner=none filed=2026-11-24 src=coordinator/agent-reports/land-mk39-alpha-1124.md#nit repo=mk :: the mk gate script pins 552 tests (560 run); assert 0 failed instead.
- [mk-speed-claim-unestablished] status=open grade=M kind=perf owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-item6-six-prs.md#m2 repo=mk :: the line-tables speed claim for mk is not established, since the builder's A/B is noisy and mk's cold build got slower (17 s to 27 s); the PR body should not state a gain.

### `mk-exit-codes-manual-lockstep` — the toolkit manual's mk chapter still states the pre-cutover exit codes (`cross-repo`)

- Surfaced: 2026-11-26, the constellation exit-code cutover (mnemonic-engrave `design/SPEC_constellation_exit_codes.md` rev 5, §7b); final review `final-review-md-mk-ms.md` M-6. Companion: md's `md-exit-codes-manual-lockstep`.
- What: mk-cli's codes changed (CHANGELOG [Unreleased] BREAKING entry); the manual is updated only in mnemonic-toolkit. Lines (toolkit `docs/manual/src/40-cli-reference/44-mk-cli.md`, at the toolkit rev the survey read):
  - `:35, :43, :56, :121`: the exit-64 notes. A bad stub, fingerprint, path or key record is now 2; an output that is one of the inputs is 8; a key not in its keyed policy, or an origin that contradicts its slot, is 1.
  - `:259-266`: the repair table (0/5/2/1) becomes 0 / 16 / 22 / 2. 16 = a correction (verified, or a short set verifiable later); 22 = a corrected string that is not a card, still printed; 2 = invalid, with nothing printed for an uncorrectable string, a clean non-chunk or non-decoding single string, strings that are not one card's chunk set, or a complete set that does not decode; a printed card that fails the key-origin checks is 2 (18 corrected). Do not list 20 (unreachable in mk). `--json` gains `not_a_card` and `incomplete`.
  - `:268-284`: the 5-against-4 asymmetry is gone (both are 16).
  - `:311-322`: the repair verification prose, to the above.
  - `:451-453`: verify 0/1/4 becomes 0 / 1 / 2, plus 16 after a correction (17, 18); `verify --json` gains `"corrected"`.
  - `:617-627`: the mk exit-code table, replaced by spec §3 and the `--help` legend.
  - `:629`: the stdout-failure rule: a stdout failure now adds 32 (Unix; Windows gap in the CHANGELOG).
  - decode/inspect/address/derive on a card that fails the key-origin checks: printed with a warning, exit 2 (was 0).
  - no input named at all: 64; a named input that is empty: 2.
  - also the GUI manual `docs/manual-gui` `70-mk/*` and `32-run-and-output.md:63-69`, and any quoted `--help` text (each verb now ends with an "Exit status:" line).
- Owner: the toolkit agent's manual pass for the cutover.
- Status: `open`. Tier: `cross-repo`.

### `mk1-mixed-chunk-set-id-exits-0` — chunks of two different sets that cover every index are reassembled (`cross-repo`, resolved)

- Surfaced: 2026-11-26, the exit-code cutover's final review (mnemonic-engrave `design/agent-reports/exit-codes-2026-11-26/final-review-toolkit-gui.md` N5; `final-review-md-mk-ms.md` consistency table). Companion: mnemonic-toolkit `design/FOLLOWUPS.md` `mk1-mixed-chunk-set-id-exits-0`.
- What: two mk1 chunks whose `chunk_set_id`s differ but whose indices together cover every index of the set exit 0 in `mk` (16 if corrected), and the same in `mnemonic`. md refuses chunks of two cards (2) and mr refuses strings of two chunk sets. Find whether the check is missing in mk-codec's reassembly or only in mk-cli's grouping, then refuse (2) with a vector. Listed as an open question for Brian in the exit-code spec rev 6 §2b.
- Ruling (Brian, 2026-11-26): refuse as INVALID (2), nothing printed, as a suspected miscorrection or two cards mixed. The check was missing only in mk-cli's `repair` grouping: mk-codec's reassembly (and so `decode`, `inspect`, `verify`, `address`, `derive`) already refuses any input with two set ids (`ChunkSetIdMismatch`, 2). `repair` takes a batch of cards, so it refuses the ruled shape only: two or more SHORT groups that declare one total and whose indices together cover every index of it. Short groups that do not cover stay separate incomplete sets (decision 7); a complete group is a card by itself and never counts.
- Status: `resolved cdcaeb4`. Tier: `cross-repo`.
- [mk-cli-md-codec-pin-unpublished] status=open grade=L kind=dep owner=none filed=2026-11-25 src=BugHunt-2026-11-25-fable.md#mk1,mk3 repo=mk :: mk-cli resolves md-codec 0.42.0, the newest release on crates.io (checked 2026-11-25), so `--from-md1` cannot read md1 wire version 8 (md-codec 0.46.0+) and mk-cli carries its own non-ASCII refusal in `decode_md1_card` (md-codec 0.48.5's fix). Owed: an md-codec release on crates.io (descriptor-mnemonic; note its miniscript `[patch.crates-io]` rev, which a crates.io consumer cannot repeat silently), then the mk-cli pin bump with `vendor/`, a wire-version-8 `--from-md1` row, and removal of the local ASCII guard and the wire-version hint in `CliError::message`.
- [mk-bh1125-r1-m1-flag-values-echoed] status=open grade=M kind=security owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r1.md#m1 repo=mk :: `--policy-id-stub`, `--origin-fingerprint` and `--origin-path` parsers (`cmd/mod.rs` parse_stub_hex, parse_fingerprint, parse_derivation_path) still quote their value with {s:?}, so an xprv landing in one of them (for example after an unquoted path's apostrophes swallow later arguments) is printed whole, also in --json; run `contains_private_key_text` there too.
- [mk-bh1125-r1-m2-json-membership-signal] status=open grade=M kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r1.md#m2 repo=mk :: `mk verify --from-md1 --json` gives the same success envelope for a proven membership and a stub-only pass (keyless or sparse policy); the stub-only signal is a stderr note only. Consider an additive per-policy `membership: checked|stub_only` field (JSON shape change: toolkit and GUI lockstep).
- [mk-bh1125-r1-m3-help-manual-verify] status=open grade=M kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r1.md#m3 repo=mk :: `mk verify --from-md1` help (verify.rs) and toolkit `44-mk-cli.md` still describe it as a stub source only; document the cosigner/origin mismatches (field `cosigner`, exit 4), the stub-only note, the private-key refusal and the md1 non-ASCII and wire-version limits.
- [mk-bh1125-r1-m4-test-gaps] status=open grade=M kind=test owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r1.md#m4 repo=mk :: no rows for verify's duplicate-key arm (REP fixture), for NOFP/ELIDED/SIGNET verify, for a stub-only note under --json, or for token-start versus substring private-prefix detection; `PRIVATE_VERSIONS.contains` (slip132.rs) is unreachable for a well-formed payload (say so or drop it).
- [mk-bh1125-r1-n1-four-char-head] status=open grade=N kind=security owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r1.md#n1 repo=mk :: `invalid_xpub` prints the first four characters of other invalid text (about 11-17 bits of a phrase, hex key or WIF), on `--xpub` and also on the key-file route through a `[fp/path]<secret>` record (review r2 M1); print the head only when it is a known public prefix.
- [mk-bh1125-r1-n2-wording] status=open grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r1.md#n2 repo=mk :: the mk#1 wire-version hint suggests --policy-id-stub also under `mk verify` (prefer "run the policy through a newer md/toolkit"); the duplicate-key mismatch reads "got the wallet policy with stub ... holds ..." (grammar).
- [mk-bh1125-r1-n3-template-note-noise] status=open grade=N kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r1.md#n3 repo=mk :: the stub-only stderr note now fires on every ordinary single-sig template verify; a wrapper treating any stderr as a warning will flag it (by design).
- [mk-bh1125-r2-m1-keyfile-four-char-head] status=open grade=M kind=security owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r2.md#r2-m1 refs=BugHunt-2026-11-25-fable.md#mk4 repo=mk :: a `--keys`/`--in` record `[fp/path]<secret>` whose key is not an xpub reaches `invalid_xpub` (keyfile.rs parse_xpub_normalized call) and prints the secret's first four characters and its length; the CHANGELOG and the keyfile.rs comment now say so. Fix by mapping that failure to a record message (keeping the SLIP-0132 path-mismatch error), or by implementing r1 N1.
- [mk-bh1125-r2-m2-keyfile-maperr-untested] status=open grade=M kind=test owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r2.md#r2-m2 refs=BugHunt-2026-11-25-fable.md#mk4 repo=mk :: the two new keyfile.rs map_err arms (fingerprint, derivation path) have no test row, so removing either would bring back the quoted-input leak with the suite green; add `[<WIF>/84h]<xpub>` and `[3442193e/<WIF>]<xpub>` rows, and a `[fp/path]<WIF>` row once r2 M1 is decided (`assert_not_echoed` skips the first four characters).
- [mk-bh1125-r2-n1-path-reason-dropped] status=open grade=N kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r2.md#r2-n1 refs=BugHunt-2026-11-25-fable.md#mk4 repo=mk :: keyfile.rs drops the bip32 error for a bad record path, so `48'/0'/0'/2''` or a child index of 2^31 or more reads only "does not parse"; appending the data-free bip32 `{e}` would restore the reason.
- [mk-bh1125-fable-m1-elided-origin-remedy] status=open grade=M kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-fable.md#f-m1 refs=BugHunt-2026-11-25-fable.md#mk2 repo=mk :: `mk verify --from-md1` (verify.rs:262-279) now exits 4 on origin_path for a card at its real origin against a keyed md1 that states no origin for that key (standard origin filled), consistent with `mk encode`, but without encode's remedy, so an operator may re-engrave a correct plate; append encode's "re-encode the md1 with the keys' real origins ... and mint against the new md1" to the standard_filled note, add an ELIDED-fixture verify row, and mention the case in the CHANGELOG entry.
- [mk-bh1125-fable-nits] status=open grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-fable.md#f-n2 refs=BugHunt-2026-11-25-fable.md#mk3 repo=mk :: (F-N2) a non-ASCII character in one chunk of an md1 set that does not alias the right symbol makes that chunk its own group (grouping runs before the guard), so the error reads "chunk set incomplete: got 3 chunks, expected 4" although all four were supplied; run the ASCII check over every --from-md1 value before group_md1_cards and add a chunked row. (F-N3) removing derive_stub_from_md1_card left its doc as a detached // block in cmd/mod.rs:275-298, out of rustdoc and reading as attached to xpub_identity_65; move it into decode_md1_card's doc comment.
- [mk45-changelog-gap-0-3-0-4-0] status=open grade=M kind=docs owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-mk45-1129.md#m1 repo=mk :: crates/mk-codec/CHANGELOG.md:9-10 and CHANGELOG.md:1-8 call the root file the only record for mk-codec 0.1.0 to 0.4.2, but it has no entries for 0.3.0, 0.3.1 or 0.4.0; say 0.1.0 to 0.2.2, 0.4.1 and 0.4.2 are in the root and add "(0.3.0, 0.3.1 and 0.4.0 have no entry; use `git log --oneline mk-codec-v0.4.2` and the tag list.)".
- [mk45-readme-time-bound-versions] status=open grade=M kind=docs owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-mk45-1129.md#m2 repo=mk :: crates/mk-cli/README.md "newest md-codec on crates.io (0.42.0)" and "newest release there is 0.12.1" are time-bound and go stale at the next publish; write "the md-codec 0.42.0 this tree pins" and "0.12.1 at the time of writing".
- [mk45-mk-cli-rustdoc-warnings] status=open grade=N kind=docs owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-mk45-1129.md#n1 repo=mk :: `cargo doc -D warnings -p mk-cli` fails on files outside the PR (format.rs:49 unresolved link `conformance`; out.rs:9 unclosed `<error>`); CI does not run it.
- [mk-out-stream-alias-macos] status=open grade=I kind=input owner=none filed=2026-11-30 src=descriptor-mnemonic/design/FIX_md_macos_out_stdio_alias.md#8 refs=io-lib-stdio-alias-identity repo=mk :: macOS: mk encode --out /dev/stdout onto its own input (crates/mk-cli/src/cmd/encode.rs:635 same_file(Endpoint::Path(out))) is not refused, as md n9 was; untested (no n9-shaped row); fixed by io-lib-stdio-alias-identity or an md-style descriptor check.
- [mk-repair-help-pointer-no-final-period] status=open grade=N kind=ux owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-repair-hide-mk-1201.md:33 repo=mk :: mk repair -h prints the pointer without its final period because clap trims the short about; cosmetic.
- [mk-clap-tip-hidden-flag] status=open grade=N kind=ux owner=none filed=2026-12-01 src=design/FIX_mk_deadcode_g3.md#5.3 :: A mistyped mk encode flag (e.g. --force-bogus) gets clap's tip "a similar argument exists: '--force-long-code'", naming a hidden flag that is refused; following it gives the refusal, so harmless.
- [rv-dc-mk-red-summary-fail-fast] status=open grade=M kind=test owner=none filed=2026-12-01 src=refugium-coordinator:coordinator/agent-reports/rv-fix-dc-mk-1201.md#M1 repo=mk :: FIX_mk_deadcode_g3.md 5.2 prints RED summary "7 tests run: 0 passed, 7 failed" but its printed command (no --no-fail-fast) reports "6/7 tests run: 0 passed, 6 failed"; add --no-fail-fast to the section 5 command.
- [rv-dc-mk-changelog-breaking] status=open grade=M kind=docs owner=none filed=2026-12-01 src=refugium-coordinator:coordinator/agent-reports/rv-fix-dc-mk-1201.md#M2 repo=mk :: The new mk-cli CHANGELOG entry (FIX_mk_deadcode_g3.md 3.2) turns an exit-0 command into exit 64 but is not marked **BREAKING:** as the file does for the like refusal of --separator hyphen/comma (CHANGELOG.md L234); prefix the entry with BREAKING:.
- [rv-dc-mk-bch-text-per-string] status=open grade=N kind=ux owner=none filed=2026-12-01 src=refugium-coordinator:coordinator/agent-reports/rv-fix-dc-mk-1201.md#N1 repo=mk :: The --force-long-code refusal says mk picks the regular or long BCH code "from the card's size"; mk-codec picks it per string from that string's length (pipeline.rs L15-21), so a chunked card can mix both; harmless, the advice "drop the flag" is right.
- [rv-dc-mk-clap-usage-hidden-flag] status=open grade=N kind=ux owner=none filed=2026-12-01 src=refugium-coordinator:coordinator/agent-reports/rv-fix-dc-mk-1201.md#N2 repo=mk :: mk encode --force-chunked=true (GREEN binary) gets clap's "unexpected value 'true'" error with "Usage: mk encode --force-chunked", naming the hidden flag; exit 64, and dropping the value gives the refusal; extend mk-clap-tip-hidden-flag.
- [mk-force-flag-refusal-before-exclusivity] status=open grade=N kind=ux owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/whole-diff-mk51-1201.md#nit repo=mk :: The mk encode force-flag refusal precedes the --privacy-preserving and --in/--keys exclusivity checks, so a command with two usage faults names the force flag first; harmless (exit 64 either way), not tested.
- [mk-claude-md-stale-test-count-and-workspace] status=open grade=M kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-docs-g4-mk-1201.md#m1 :: CLAUDE.md:63 "As of 32f273e, 46 unit tests pass + 4 ignored scaffolds for Phase 5 work" is false at head (v0.6.0 crates, no Phase 5): say "`cargo test -p mk-codec` runs all tests"; CLAUDE.md:64 "The repo has its own Cargo.toml workspace at crates/mk-codec" contradicts the new "Cargo workspace" sentence at :20: say "The repo is a Cargo workspace (crates/mk-codec, crates/mk-cli). md-codec is in a separate repo and workspace."
- [mk-claude-md-root-changelog-draft-050] status=open grade=M kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-docs-g4-mk-1201.md#m2 :: CLAUDE.md:20 "The root CHANGELOG.md is frozen and holds only mk-codec 0.1.0 to 0.4.2" omits the superseded draft [0.5.0] entry the root file also holds; say "holds mk-codec 0.1.0 to 0.4.2, plus a superseded 0.5.0 draft".
- [mk-claude-md-decisions-range-stale] status=open grade=N kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-docs-g4-mk-1201.md#n1 :: CLAUDE.md where-things-live line 28 says DECISIONS "D-1..D-15" but DECISIONS.md has D-16 (:202); say "D-1..D-16".
[cc1205-mk-f1-hrp-echo] status=open grade=M kind=secret owner=none filed=2026-12-05 src=coordinator/agent-reports/grade-codex-constellation-1205.md refs=mk-bh1125-r1-m1-flag-values-echoed repo=mk :: mk-codec decode_string (bch.rs:667-683) echoes the whole separator-stripped input line in InvalidHrp, so `mk decode --in <phrase file>` prints the phrase (text and JSON); fix: a fixed InvalidHrp text plus value-free flag errors (r1-m1).
[cc1205-mk-f3-json-membership] status=open grade=M kind=ux owner=none filed=2026-12-05 src=coordinator/agent-reports/grade-codex-constellation-1205.md refs=mk-bh1125-r1-m2-json-membership-signal repo=mk :: mk verify --json adds "membership": [{"policy_id_stub": "<8 hex>", "result": "checked" | "stub_only"}], one object per --from-md1 policy in given order, absent without --from-md1; ok, exit code, schema_version and text mode unchanged; RED test first; manual 44-mk-cli.md lockstep; the toolkit verify takes the same field when verify moves (ruling R4).
[cc1205-mk-f4-v8-binding-test] status=open grade=M kind=test owner=none filed=2026-12-05 src=coordinator/agent-reports/grade-codex-constellation-1205.md refs=mk-cli-md-codec-pin-unpublished repo=mk :: RED row: checked --from-md1 binding against a wire-v8 md1 card; closes with 868 once a crates.io md-codec reads v8; no git dependency in published mk-cli (ruling R5).
[mk-cli-md-codec-pin-unpublished] status=open grade=M kind=supply owner=none filed=2026-11-25 src=BugHunt-2026-11-25-fable.md#mk1,mk3 repo=mk :: (2026-12-05: grade L and kind dep are not valid values; regraded to M, kind supply; fails closed and names --policy-id-stub; cc1205 grade R5.)
[cc1205-mk-f5-infer-soft-origin] status=open grade=N kind=ux owner=none filed=2026-12-05 src=coordinator/agent-reports/grade-codex-constellation-1205.md repo=mk :: address.rs:185-187 message becomes "--address-type required: cannot infer an address type from card origin {origin_path} (only three-step single-sig paths whose first step is 44', 49', 84' or 86' auto-infer)"; spec SPEC_mk_derive_address.md:45 unchanged (ruling R6); with address's move to the toolkit.
- [mk-clapecho-fixdoc-prior-texts] status=open grade=M kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-mk-clapecho-1208.md#m2 repo=mk :: FIX_mk_argv_echo_class §5 omits three prior docs that quote a superseded text: FIX_mk_fd_derive_guards.md:173, FIX_bughunt_mk.md:53, FIX_mk_deadcode_g3.md:254.
- [mk-clapecho-fixdoc-ci-trigger] status=open grade=M kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-mk-clapecho-1208.md#m4 repo=mk :: FIX_mk_argv_echo_class §10 says the ci.yml jobs that run on a PR; ci.yml has no pull_request trigger (push to main or ci/** only), and the fmt job's ci/shared-ci.sha256 check is not listed.
- [mk-clapecho-fixdoc-xpub-head] status=open grade=M kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-mk-clapecho-1208.md#m1 refs=mk-bh1125-r1-n1-four-char-head,mk-bh1125-r2-m1-keyfile-four-char-head repo=mk :: FIX_mk_argv_echo_class claims the argv echo class closed in mk (§13 none left) while invalid_xpub still prints a rejected --xpub value's first four characters (a phrase's first word); list it in §3 and §13.
- [mk-clapecho-wording-w4-forms] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-mk-clapecho-1208.md#n1 repo=mk :: the MKE-W4 WORDING row omits three printed forms: --range end (not echoed), --policy-id-stub got <n> bytes without the value, --path has no steps.
- [mk-clapecho-fixdoc-site-lines] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-mk-clapecho-1208.md#n2 repo=mk :: FIX_mk_argv_echo_class §1 site lines are patch hunk starts (cmd/mod.rs:21 and :34 are blank, derive.rs:126 a doc comment), not the lines that print.
- [mk-vectors-success-line-names-dir] status=open grade=N kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-mk-clapecho-1208.md#n3 repo=mk :: mk vectors --out <phrase> creates that directory and prints wrote 41 vector file(s) to <phrase> at rc 0; kept by the architect's ruling (success lines name what mk wrote); recorded for the release audit.
- [bh-mk-i7-in-dash] status=closed@985a698 grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#i7 :: mk decode/address/derive --in - reads a file named - (mod.rs:441), while encode --in/--keys - read stdin (keyfile.rs:114); align after Q3. (2026-12-08: --in - and --from-md1-set - read stdin, FIX_in_dash_stdin, §6j J1.)
- [mk-in-dash-r7-read-once-untested] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-mk-1208.md repo=mk :: Test in_dash_r7_in_dash_and_dash_read_once (tests/in_dash_stdin.rs) survives a fault where mod.rs `--in -` no longer sets `consumed_stdin` (13/13 still pass), since D2's read-once is observable only on a terminal; fix: leave as is, or note in the test that D2 is untestable without a tty.
- [mk-in-dash-stdin-read-duplicated] status=open grade=N kind=tooling owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-mk-1208.md repo=mk :: The mod.rs `--in -` branch duplicates the positional stdin read (4 lines); a shared helper would remove it (not required by the doc).
- [mk-decode-dash-dash-read-once] status=closed@bec73b55 grade=M kind=input owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=mk-md-decode-dash-twice-silent repo=mk :: mk decode/inspect/verify/address/derive/repair - - (and --in - -) read stdin once, and mk encode --keys - --from-md1-set - failed at 2; refused at 64 with the §6j J2 text (2026-12-10: fixed).
- [mk-silent-tty-wait] status=closed@bec73b55 grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=constellation-silent-tty-waits repo=mk :: every mk stdin read at a terminal prints the §6j J3 line; the constellation item stays open for the other tools (2026-12-10: fixed).
- [mk-decode-bom-refused] status=closed@bec73b55 grade=M kind=input owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md repo=mk :: one leading UTF-8 BOM is removed from mk1 strings read from stdin or an --in file (§6j J4) (2026-12-10: fixed).
- [mk-out-dash-is-file] status=closed@bec73b55 grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=constellation-out-dash-is-file repo=mk :: mk encode --out - is stdout and --json --out - is refused at 64 (§6j J6); the constellation item stays open for the other tools (2026-12-10: fixed).
- [mk-out-replace-notice] status=closed@bec73b55 grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=constellation-out-replace-notice-unbuilt repo=mk :: mk encode prints mk: replaced <path> when --out replaces a file, and stdin through - is never the same file as --out (§6j J8) (2026-12-10: fixed).
- [mk-leading-dash-no-remedy] status=closed@bec73b55 grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=ms-mk-leading-dash-no-remedy repo=mk :: a leading-dash value after an mk value option gets the §6j J10 tip; no tip for a positional (logged narrowing) (2026-12-10: fixed).
- [mk-manual-same-file-exit-64] status=open grade=M kind=docs owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md#7 repo=mnemonic-toolkit :: 44-mk-cli.md line 42 says the --out same-file refusal is exit 64; mk exits 8 (R59); the §7 lockstep text fixes it in the tk PR.
- [mk-in-dash-r7-read-once-untested] status=closed@bec73b55 grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-mk-1208.md repo=mk :: Test in_dash_r7_in_dash_and_dash_read_once (tests/in_dash_stdin.rs) survives a fault where mod.rs 
- [mk-stdio-j2-json-envelope-into-stdin-file] status=open grade=M kind=ux owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mk-stdio-1210.md#m-1 repo=mk :: mk encode --json --keys - --from-md1-set - < k.txt >> k.txt appends the J2 usage envelope to k.txt (J2 runs before X2, W6), where bd8541e refused X2 on stderr and left k.txt alone; same as every mk usage error under --json today.
- [mk-stdio-replace-line-not-first] status=open grade=M kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mk-stdio-1210.md#m-2 repo=mk :: FIX_stdio_contract D12 says mk: replaced is the first stderr line, but the --chunk-set-id warning and the partial-cosigner note print before the write.
- [mk-stdio-manual-paragraph-under-repair] status=open grade=M kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mk-stdio-1210.md#m-3 repo=mnemonic-toolkit :: the FIX_stdio_contract §7 J2/J3/J4 paragraph lands in 44-mk-cli.md's mk repair section (Stdin via -), not in a tool-wide place.
- [mk-stdio-followups-edit-not-append] status=open grade=M kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mk-stdio-1210.md#m-4 repo=mk :: FIX_stdio_contract §8 tells the pusher to edit the mk-in-dash-r7-read-once-untested line; the format is append-only, so a new closed@ line is appended instead.
- [mk-stdio-manual-line-409] status=open grade=N kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mk-stdio-1210.md#n-1 repo=mk :: FIX_stdio_contract §7 cites 44-mk-cli.md line 409; the old text is on line 410 at tk a399b9f5.
- [mk-stdio-changelog-tip-text] status=open grade=N kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mk-stdio-1210.md#n-2 repo=mk :: FIX_stdio_contract §3.4 CHANGELOG gives the leading-dash tip as always ending or ./VALUE; a non-path option's tip has no ./VALUE.
- [mk-stdio-md1-set-ordinal-names] status=open grade=N kind=ux owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mk-stdio-1210.md#n-3 repo=mk :: the J2 text names the second --from-md1-set while the existing messages call the same file --from-md1-set file 2 (MKE-W2); W1 should log the difference.
- [mk-stdio-docs-only-rows-tsv] status=closed@b19a471 grade=N kind=tooling owner=none filed=2026-12-10 src=coordinator/agent-reports/build-stdio-contract-mk-1210.md repo=mk :: a test that include_str!s a design/ file needs a "- " rule in ci/docs-only-paths.txt (shared-ci / code-docs-check.sh fails otherwise); FIX doc §3 lists no ci/ change (2026-12-10: added for design/FIX_stdio_contract.rows.tsv).
- [mk-stdio-help-count-pin] status=closed@3e5af37 grade=N kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/build-stdio-contract-mk-1210.md repo=mk :: FIX_stdio_contract §6 "tests that change" omits in_dash_stdin.rs in_dash_r13_help_names_dash (counts --help lines naming a file called dash as dot-slash-dash across seven verbs; mk encode --help now has two); expectation 7 -> 8 (2026-12-10: fixed).
- [mk-stdio-r13-aggregate-count] status=open grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-mk57-s2-1210.md#m-1 repo=mk :: in_dash_r13 counts the phrase over seven verbs plus a second encode line (8); a verb losing the phrase while encode gains another line still passes; assert per verb (encode 2, others 1).
- [mk-stdio-pty-rows-timeout-flake] status=open grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-mk57-s2-1210.md#m-2 repo=mk :: pty rows R20-R24 use timeout 2 (R26 timeout 3) around script; on a heavily loaded CI host mk may not print before the kill and the row fails; raise to 5 and keep sleep > timeout.
- [mk-stdio-replaced-eprintln] status=open grade=N kind=ux owner=none filed=2026-12-10 src=coordinator/agent-reports/review-mk57-s2-1210.md#n-1 repo=mk :: the replace line and the J3 hint use eprintln! (panics if stderr is closed) where the rest of encode.rs uses crate::out::stderr_write; use the latter.
- [stdio-runner-relative-bindir] status=open grade=M kind=test owner=none filed=2026-12-13 src=coordinator/agent-reports/review-fixdoc-mini-md-mt-1213.md#m-1 :: design/FIX_stdio_contract.run-rows.sh (md, mk, mt, ms, mr, me) cd's into the row dir before PATH="$bindir:$PATH", so a relative BIN_DIR (e.g. target/debug) names nothing and every row silently runs the installed binary from PATH; absolutize it (`bindir=$(cd "$2" && pwd) ... || exit 2`) so a wrong or relative BIN_DIR runs the build or stops
- [stdio-fixture-bash-func-export] status=closed@9ebcabcd grade=I kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mini-mdmkmt-s1-1214.md repo=mnemonic-key :: closed for mnemonic-key by the Daybreak miniscript PR (fixture drops BASH_FUNC_* and pins SHELL/BASH_ENV; runner unset -f); still open for me, mr, ms (2026-12-14: per-repo record).
- [stdio-runner-bash-env-preamble] status=open grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mini-mdmkmt-s1-1214.md#m-1 refs=stdio-runner-relative-bindir,stdio-fixture-bash-func-export :: design/FIX_stdio_contract.run-rows.sh (md, mk, mt at the mini heads) runs the caller's BASH_ENV in its own shell before `unset -f`, so a BASH_ENV that exports and `readonly -f`-locks a function named like the binary, or enables expand_aliases and aliases `env`, makes every row run the installed binary (false PASS); re-exec without BASH_ENV first and fail closed on `unset -f`
- [stdio-pins-no-self-test] status=open grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mini-mdmkmt-s2-1214.md#m1 repo=mnemonic-key :: no committed row asserts the stdio fixture/runner pins: under bash with no BASH_ENV (CI) deleting any one pin still passes every row; a self-test that sets fish SHELL, BASH_ENV and an exported function in its own process and checks the row env is in the report (run on mt: GREEN at head, rc 100 per deleted pin).
- [mk-advisory-private-line-parity-daybreak] status=open grade=N kind=ux owner=none filed=2026-12-13 src=coordinator/agent-reports/author-fix-daybreak-ms-callers-1213.md#f-3 repo=mnemonic-key :: mk-cli output_advisory.rs:30 PrivateKeyMaterial line (never constructed) and tests/cli_output_class.rs byte_parity_advisory_lines keep the pre-Daybreak text after tk-1 and ms-1 change it; re-sync the copy
- [mk60-generator-family-roll] status=open grade=M kind=docs owner=mk-release-0-7-0 filed=2026-12-14 src=coordinator/agent-reports/review-mk60-1214.md#m1 refs=mk-d1-generator-family-token repo=mk :: mk-codec is 0.7.0 but GENERATOR_FAMILY is "mk-codec 0.6" while consts.rs:47-49 says minor bumps roll it; roll to "mk-codec 0.7" and regenerate the corpus in the release commit, or amend the doc comment.
- [mk60-keyfile-record-length] status=open grade=M kind=secret owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mk60-1214.md#secret-findings repo=mk :: keyfile.rs usage() prints a malformed record's character count (a pasted phrase line -> "31 characters"); drop the count, as MK-02 did for invalid_xpub.
- [mk-publish-needs-md-codec-on-crates] status=open grade=M kind=tooling owner=none filed=2026-12-22 repo=mk :: Before mk-cli is published, md-codec 0.50.0 and the miniscript it needs must be on crates.io, and the git parts of the md-codec pin and the [patch.crates-io] miniscript entry taken out.
- [mk-wire-version-8-test-name] status=open grade=N kind=test owner=none filed=2026-12-22 repo=mk :: The test wire_version_8_names_the_limit in crates/mk-cli/tests/bh1125_md1_intake.rs names a limit that the message it checks no longer states.
- [mk-row-scripts-stale-texts] status=open grade=M kind=test owner=none filed=2026-12-22 src=agent-reports/build-versioning-B-1222.md repo=mk :: scripts/mk-fa-line-readers-rows.sh, mk-fe-keyed-policy-rows.sh and mk-out-writes-rows.sh are red in green mode on origin/main 2e715da1 (12, 6 and 20 rows).
- [mk-out-stream-alias-macos] status=closed@a38c9a1 grade=I kind=input owner=none filed=2026-11-30 src=descriptor-mnemonic/design/FIX_md_macos_out_stdio_alias.md#8 refs=io-lib-stdio-alias-identity repo=mk :: macOS: mk encode --out /dev/stdout onto its own input (crates/mk-cli/src/cmd/encode.rs:635 same_file(Endpoint::Path(out))) is not refused, as md n9 was; untested (no n9-shaped row); fixed by io-lib-stdio-alias-identity or an md-style descriptor check. (2026-12-24: test redirected_stdout_name_cannot_write_into_the_input.)
- [mk-fix-gui-separators-dropdown-lockstep] status=closed@b91aee7 grade=I kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-single-print-r3.md#i-1 :: mk FIX 8a-ter deletes the hyphen/comma manual sections but 8b keeps SEPARATORS = space,hyphen,comma in mnemonic-gui mk.rs:15, so check_outline_coverage fails (expects 3 bullets, got 1); cut SEPARATORS to space, delete lines 75-85 not 75-86, and drop the stale line 60-62 sentence. (2026-12-24: mnemonic-gui commit: SEPARATORS is space only; manual-gui lists space only.)
- [stub-keyed-wallet-binding-at-mint] status=open grade=I kind=funds owner=none filed=2026-12-24 src=design/FOLLOWUPS.md#497 repo=mnemonic-key :: a card minted from a keyless md1 template carries the template id as its stub (crates/mk-cli/src/cmd/mod.rs:407-411), so two wallets of one shape share it and a foreign card can seat; needs a decision before v1.0; descriptor-mnemonic FOLLOWUPS:2350 is the same defect.
- [coin-type-refusal-path-net-overlap] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fix-ci-mk-me-final-1224.md repo=mnemonic-key :: S-KEY's "wallet is for <path net>" sentence also matches an existing wallet that shows another path and then exports at the written path (mk and me).
- [mk-coin-type-key-number-is-not-the-slot] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fix-ci-mk-s1-1224.md repo=mk :: mk encode names a mismatched key "key @<i>" by input order, while its policy messages and md use @<i> for the wallet's slot; with a key file in another order "key @0" is slot @1. Name the fingerprint too (part of the I-1 text).
- [mk-derive-silent-on-coin-type] status=open grade=N kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fix-ci-mk-s1-1224.md repo=mk :: mk derive prints "network: mainnet" beside parent_origin_path 84'/1'/0' without a word; SPEC_network_rule_rest 3.1 names neither a check nor an exemption for derive. No bypass: mk encode still checks the child key.
- [mk-vectors-out-plain-write] status=open grade=N kind=tooling owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fix-ci-mk-s1-1224.md repo=mk :: mk vectors --out writes its public test vectors with std::fs::write (vectors.rs:86), outside the FIFO guard; a FIFO planted at a vector's name blocks the run. Nothing private is written.
- [bh-mk-m1-encode-path-count-wrap] status=closed@a38c9a1 grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m1 :: pub bytecode::encode_path wrapped the component count (2026-12-24: validate_path refuses over ten components first).
- [bh-mk-m2-reassemble-mixed-version] status=closed@a38c9a1 grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m2 :: reassemble_from_chunks ignored fragment versions (2026-12-24: every fragment is checked; test reassemble_checks_the_version_of_every_fragment).
- [bh-mk-m3-encode-5bit-symbol-range] status=closed@a38c9a1 grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m3 :: encode_5bit_to_string panicked on a symbol of 32 or more (2026-12-24: returns InvalidSymbol).
- [bh-mk-m11-api-doc-fingerprint-label] status=closed@a38c9a1 grade=M kind=docs owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m11 :: API doc labelled the origin fingerprint as the xpub fingerprint (2026-12-24: relabelled).
- [mk-bh1125-r1-m2-json-membership-signal] status=closed@a38c9a1 grade=M kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r1.md#m2 repo=mk :: verify --json did not tell a proven membership from a stub-only pass (2026-12-24: membership field added).
- [rv-dc-mk-changelog-breaking] status=closed@d2d8cc9 grade=M kind=docs owner=none filed=2026-12-01 src=refugium-coordinator:coordinator/agent-reports/rv-fix-dc-mk-1201.md#M2 repo=mk :: force-flag refusal entry not marked BREAKING (2026-12-24: it is).
- [mk-claude-md-stale-test-count-and-workspace] status=closed@5abf9a2 grade=M kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-docs-g4-mk-1201.md#m1 :: CLAUDE.md test count and workspace text were stale (2026-12-24: rewritten).
- [mk-claude-md-decisions-range-stale] status=closed@5abf9a2 grade=N kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-docs-g4-mk-1201.md#n1 :: CLAUDE.md DECISIONS range (2026-12-24: says D-1..D-16).
- [mk-clapecho-fixdoc-xpub-head] status=closed@a38c9a1 grade=M kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-mk-clapecho-1208.md#m1 refs=mk-bh1125-r1-n1-four-char-head,mk-bh1125-r2-m1-keyfile-four-char-head repo=mk :: invalid_xpub printed four characters of the value (2026-12-24: it echoes nothing).
- [mk-manual-same-file-exit-64] status=closed@3ab1afd2 grade=M kind=docs owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md#7 repo=mnemonic-toolkit :: manual said exit 64 for the same-file refusal (2026-12-24: says 8; commit is in mnemonic-toolkit).
- [mk-stdio-manual-paragraph-under-repair] status=closed@9e10f807 grade=M kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mk-stdio-1210.md#m-3 repo=mnemonic-toolkit :: stdin paragraph placement (2026-12-24: it sits under Exit codes; commit is in mnemonic-toolkit).
- [mk-stdio-r13-aggregate-count] status=closed@f7f0a49 grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-mk57-s2-1210.md#m-1 repo=mk :: in_dash_r13 counted over all verbs (2026-12-24: asserts per verb).
- [mk-outw-dev-null-refused] status=closed@1c5893f grade=N kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-mk39.md#n2 repo=mk :: --out /dev/null was refused on io-lib 0.1.3 (2026-12-24: io-lib 0.1.7 writes a character device).
- [mkc17-lock-check-order] status=wontfix@moot-step-done-2026-12-24 grade=M kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mkc17-r2.md#M-1 repo=mnemonic-key :: FIX lock-diff check order (2026-12-24: the build step is done).
- [mkc17-manual-anchor] status=wontfix@moot-step-done-2026-12-24 grade=N kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-mkc-keycard-validation-r1.md#N-3 repo=mnemonic-key :: FIX manual anchor (2026-12-24: the manual edit is made).
- [alpha-ci-m6-mk] status=wontfix@moot-no-such-workflows-2026-12-24 grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m6 repo=mk :: all-skipped runs on a default-branch push (2026-12-24: mk has no such workflow).
- [mk-speed-claim-unestablished] status=wontfix@moot-pr-past-2026-12-24 grade=M kind=perf owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-item6-six-prs.md#m2 repo=mk :: speed claim in a PR body (2026-12-24: that PR is past; no CHANGELOG states a gain).
- [rv-dc-mk-red-summary-fail-fast] status=wontfix@moot-step-done-2026-12-24 grade=M kind=test owner=none filed=2026-12-01 src=refugium-coordinator:coordinator/agent-reports/rv-fix-dc-mk-1201.md#M1 repo=mk :: RED summary in a built FIX (2026-12-24: the RED step is done).
- [mk-stdio-followups-edit-not-append] status=wontfix@moot-appended-bec73b55 grade=M kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mk-stdio-1210.md#m-4 repo=mk :: FIX told the pusher to edit a line (2026-12-24: a closed@ line was appended).
- [mk-stdio-manual-line-409] status=wontfix@moot-step-done-2026-12-24 grade=N kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mk-stdio-1210.md#n-1 repo=mk :: FIX manual line anchor (2026-12-24: the manual edit is made).
- [mk-stdio-changelog-tip-text] status=wontfix@moot-shipped-text-right-2026-12-24 grade=N kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mk-stdio-1210.md#n-2 repo=mk :: FIX CHANGELOG tip text (2026-12-24: the shipped CHANGELOG qualifies it).
- [mk-channels-stale-engraving-card-comments] status=wontfix@dup-mk-single-print-stale-card-comments grade=N kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-single-print-r2.md :: stale engraving-card comments (2026-12-24: same defect as mk-single-print-stale-card-comments).
- [mk-cli-md-codec-pin-unpublished] status=open grade=M kind=supply owner=none filed=2026-11-25 src=BugHunt-2026-11-25-fable.md#mk1,mk3 repo=mk :: (2026-12-24: mk-cli now takes md-codec 0.50.0 by git rev e78bfdbb, which reads wire v8. Owed: the md-codec crates.io release and a version pin.)
- [mk-bh1125-fable-m1-elided-origin-remedy] status=open grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-fable.md#f-m1 refs=mk-cli-md-codec-pin-unpublished repo=mk :: (2026-12-24: the remedy text (a38c9a1) and the elided-origin verify row are in. Left: the CHANGELOG entry does not mention the standard-filled case.)
- [mk-bh1125-r1-m1-flag-values-echoed] status=closed@f21caf8 grade=M kind=secret owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r1.md#m1 repo=mk :: (2026-12-24: the three parsers say "(not echoed)"; rows crates/mk-cli/tests/no_argv_echo.rs:85-88.)
- [mk-bh1125-r2-m1-keyfile-four-char-head] status=closed@a38c9a1 grade=M kind=secret owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r2.md#r2-m1 repo=mk :: (2026-12-24: invalid_xpub prints no head and no length; test crates/mk-cli/tests/bh1125_private_key_echo.rs:197-238.)
- [mk-bh1125-r2-m2-keyfile-maperr-untested] status=closed@f7f0a49 grade=M kind=test owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r2.md#r2-m2 repo=mk :: (2026-12-24: both map_err arms have rows with assert_not_echoed, bh1125_private_key_echo.rs:216-223.)
- [mk-bh1125-fable-nits] status=open grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-fable.md#f-n2 refs=mk-cli-md-codec-pin-unpublished repo=mk :: (2026-12-24: F-N3 still true, the detached doc comment sits above cmd/mod.rs:355. F-N2, the chunk-count message for a non-ASCII character, was not re-judged.)
- [mk-bh1125-r1-n1-four-char-head] status=closed@a38c9a1 grade=N kind=secret owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r1.md#n1 repo=mk :: (2026-12-24: installed mk prints "invalid xpub (not echoed)".)
- [mk-bh1125-r2-n1-path-reason-dropped] status=open grade=N kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r2.md#r2-n1 repo=mk :: keyfile.rs:108-111 drops the bip32 error for a bad record path, so the refusal gives no reason; append the data-free error text. (2026-12-24: still true.)
- [mk-single-print-stale-card-comments] status=closed@ba607e9 grade=M kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-single-print-mk-s1.md#m-1 refs=mk-channels-stale-engraving-card-comments :: Stale comments about the removed engraving card: crates/mk-cli/src/cmd/mod.rs:370 "from the engraving card" (the FIX edited the six --in help lines only), and crates/mk-cli/tests/channels.rs:197 ("stderr engraving card ... unchanged") and :402 ("from the engraving card"); covers review-single-print-mk-s1.md M-1 and M-2, same defect as the existing id (filed grade N). (2026-12-24: fixed)
- [mkc17-compat-escape] status=closed@bf656f8 grade=M kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mkc17-r2.md#M-3 repo=mnemonic-key :: FIX section 3.8 Compatibility bullet carries backslash-escaped backticks outside a code span (2026-12-24: fixed)
- [mkc17-fix-counts-nits] status=closed@98b0cde grade=N kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-mkc-keycard-validation-r1.md#N-1 repo=mnemonic-key :: FIX section 3.1 and 3.3 "two" cases or bullets lists three (2026-12-24: fixed)
- [mkc17-ruled-id-cells] status=closed@3831ffe grade=N kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-mkc-keycard-validation-r1.md#N-2 repo=mnemonic-key :: T5 and T7 id cells carry "(RULED)" (2026-12-24: fixed)
- [mk-outw-changelog-process-text] status=closed@f166faf grade=M kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-mk39.md#m3 repo=mk :: mk-cli CHANGELOG first new bullet says "(mnemonic-io-lib 0.1.3; the FIX document says 0.1.2)"; reword to "(mnemonic-io-lib 0.1.3)" and add a one-line 0.1.3 override note at FIX line 18. (2026-12-24: fixed)
- [mk45-changelog-gap-0-3-0-4-0] status=closed@7af838c grade=M kind=docs owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-mk45-1129.md#m1 repo=mk :: crates/mk-codec/CHANGELOG.md:9-10 and CHANGELOG.md:1-8 call the root file the only record for mk-codec 0.1.0 to 0.4.2, but it has no entries for 0.3.0, 0.3.1 or 0.4.0; say 0.1.0 to 0.2.2, 0.4.1 and 0.4.2 are in the root and add "(0.3.0, 0.3.1 and 0.4.0 have no entry; use `git log --oneline mk-codec-v0.4.2` and the tag list.)". (2026-12-24: fixed)
- [mk45-readme-time-bound-versions] status=closed@9639562 grade=M kind=docs owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-mk45-1129.md#m2 repo=mk :: crates/mk-cli/README.md "newest md-codec on crates.io (0.42.0)" and "newest release there is 0.12.1" are time-bound and go stale at the next publish; write "the md-codec 0.42.0 this tree pins" and "0.12.1 at the time of writing". (2026-12-24: fixed)
- [mk-claude-md-root-changelog-draft-050] status=closed@bbb8b3c grade=M kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-docs-g4-mk-1201.md#m2 :: CLAUDE.md:20 "The root CHANGELOG.md is frozen and holds only mk-codec 0.1.0 to 0.4.2" omits the superseded draft [0.5.0] entry the root file also holds; say "holds mk-codec 0.1.0 to 0.4.2, plus a superseded 0.5.0 draft". (2026-12-24: fixed)
- [mk-refuse-line-encoding-rustdoc-wrap] status=closed@a0fa336 grade=N kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/review-mk33.md#n1 repo=mnemonic-key :: The keyfile.rs rustdoc for refuse_line_encoding has uneven line wrapping (cosmetic). (2026-12-24: fixed)
- [mk-outw-cargo-toml-width] status=closed@923658f grade=N kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-mk39.md#n3 repo=mk :: mk-cli Cargo.toml mnemonic-io-lib comment lines are reflowed over 80 columns; cosmetic. (2026-12-24: fixed)
- [mk45-mk-cli-rustdoc-warnings] status=closed@9549c88 grade=N kind=docs owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-mk45-1129.md#n1 repo=mk :: `cargo doc -D warnings -p mk-cli` fails on files outside the PR (format.rs:49 unresolved link `conformance`; out.rs:9 unclosed `<error>`); CI does not run it. (2026-12-24: fixed)
- [mk-address-count-zero-silent] status=closed@cbf8157 grade=N kind=ux owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B040.md :: mk address --count 0 prints nothing and exits 0 (address.rs:230-235); only counts above 1,000,000 are refused. (2026-12-24: fixed)
- [mk-address-oracle-chain-position-unchecked] status=closed@e0a9056 grade=N kind=test owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B039.md :: cli_address_bip_vectors.rs:125-133 asserts BIP-84 vectors with addrs.contains(..), so a receive/change chain swap in mk address still passes. (2026-12-24: fixed)
- [mk-format-unit-separator-keywords-weak] status=closed@1364f70 grade=M kind=test owner=none filed=2026-11-22 src=coordinator/agent-reports/fold-mk28-i1.md#open-items :: format.rs unit test retired_separator_keywords_name_their_replacement (about line 114) still asserts only contains("space"); the same tightening applied to the channels row applies there, left open because the fold brief said not to touch format.rs. (2026-12-24: fixed)
- [mk-repair-help-pointer-no-final-period] status=closed@1f79864 grade=N kind=ux owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-repair-hide-mk-1201.md:33 repo=mk :: mk repair -h prints the pointer without its final period because clap trims the short about; cosmetic. (2026-12-24: fixed)
- [rv-dc-mk-bch-text-per-string] status=closed@b6b5ff5 grade=N kind=ux owner=none filed=2026-12-01 src=refugium-coordinator:coordinator/agent-reports/rv-fix-dc-mk-1201.md#N1 repo=mk :: The --force-long-code refusal says mk picks the regular or long BCH code "from the card's size"; mk-codec picks it per string from that string's length (pipeline.rs L15-21), so a chunked card can mix both; harmless, the advice "drop the flag" is right. (2026-12-24: fixed)
- [mk-derive-silent-on-coin-type] status=closed@45e1d3f grade=N kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fix-ci-mk-s1-1224.md repo=mk :: mk derive prints "network: mainnet" beside parent_origin_path 84'/1'/0' without a word; SPEC_network_rule_rest 3.1 names neither a check nor an exemption for derive. No bypass: mk encode still checks the child key. (2026-12-24: fixed)
- [mk-in-dash-stdin-read-duplicated] status=closed@519cadc grade=N kind=tooling owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-mk-1208.md repo=mk :: The mod.rs `--in -` branch duplicates the positional stdin read (4 lines); a shared helper would remove it (not required by the doc). (2026-12-24: fixed)
- [mk-outw-fix-doc-truncation-stale] status=closed@dee4b802 grade=M kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-mk39.md#m2 repo=mk :: the FIX text (lines 54-58, 107, 175, 199) states that --out /dev/stdout truncates the regular file as fact, measured only on io-lib 0.1.2; io-lib 0.1.3 does not truncate (also engrave line engrave-iolib-stdio-alias-truncates is stale: close or limit to 0.1.2). (2026-12-24: fixed)
- [mk-stdio-replaced-eprintln] status=closed@dee4b802 grade=N kind=ux owner=none filed=2026-12-10 src=coordinator/agent-reports/review-mk57-s2-1210.md#n-1 repo=mk :: the replace line and the J3 hint use eprintln! (panics if stderr is closed) where the rest of encode.rs uses crate::out::stderr_write; use the latter. (2026-12-24: fixed)
- [mk-force-flag-refusal-before-exclusivity] status=wontfix@astramail-038 grade=N kind=ux owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/whole-diff-mk51-1201.md#nit repo=mk :: The mk encode force-flag refusal precedes the --privacy-preserving and --in/--keys exclusivity checks, so a command with two usage faults names the force flag first; harmless (exit 64 either way), not tested. (2026-12-24: ruled no change)
- [mk60-keyfile-record-length] status=closed@7b05276 grade=M kind=secret owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mk60-1214.md#secret-findings repo=mk :: keyfile.rs usage() prints a malformed record's character count (a pasted phrase line -> "31 characters"); drop the count, as MK-02 did for invalid_xpub. (2026-12-24: fixed)
- [mk-line-break-arms-untested] status=closed@ec2d6ec grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/review-mk33.md#m1 repo=mnemonic-key :: The U+000B, U+000C and U+2029 arms of refuse_line_encoding (crates/mk-cli/src/keyfile.rs, the Break arms) have no test; deleting each left 19/19 green. Add a test looping over the five characters (VT, FF, U+0085, U+2028, U+2029) for both the key reader and the md1 reader, asserting exit 64 and the character name, using the existing klb/slb helpers. (2026-12-24: fixed)
- [mk-outw-first-input-row] status=closed@59ab5e8 grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-mk39.md#m4 repo=mk :: the "first matching input is named" rule (R2, order --in, --keys, --from-md1-set) has no row; add `mk encode --in keys --from-md1-set keys --out keys` expecting `--out keys is the same file as --in keys` (verify before adding). (2026-12-24: fixed)
- [mk-outw-other-state-row] status=closed@59ab5e8 grade=N kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-mk39.md#proposed repo=mk :: Add a row for R3's "other" state (`mk encode --out DIR` prints the line with no state sentence); plant m10 (the `_` arm always saying "is unchanged") survives all 28 rows, and the second look (plant m1) is equivalent on io-lib 0.1.3. (2026-12-24: fixed)
- [mk-clap-tip-hidden-flag] status=closed@c8aa3a7 grade=N kind=ux owner=none filed=2026-12-01 src=design/FIX_mk_deadcode_g3.md#5.3 :: A mistyped mk encode flag (e.g. --force-bogus) gets clap's tip "a similar argument exists: '--force-long-code'", naming a hidden flag that is refused; following it gives the refusal, so harmless. (2026-12-24: fixed)
- [rv-dc-mk-clap-usage-hidden-flag] status=closed@c8aa3a7 grade=N kind=ux owner=none filed=2026-12-01 src=refugium-coordinator:coordinator/agent-reports/rv-fix-dc-mk-1201.md#N2 repo=mk :: mk encode --force-chunked=true (GREEN binary) gets clap's "unexpected value 'true'" error with "Usage: mk encode --force-chunked", naming the hidden flag; exit 64, and dropping the value gives the refusal; extend mk-clap-tip-hidden-flag. (2026-12-24: fixed)
- [mk-advisory-private-line-parity-daybreak] status=closed@6dadf62 grade=N kind=ux owner=none filed=2026-12-13 src=coordinator/agent-reports/author-fix-daybreak-ms-callers-1213.md#f-3 repo=mnemonic-key :: mk-cli output_advisory.rs:30 PrivateKeyMaterial line (never constructed) and tests/cli_output_class.rs byte_parity_advisory_lines keep the pre-Daybreak text after tk-1 and ms-1 change it; re-sync the copy (2026-12-24: fixed)
- [mk-bh1125-r2-n1-path-reason-dropped] status=closed@b6314d6 grade=N kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-r2.md#r2-n1 repo=mk :: keyfile.rs:108-111 drops the bip32 error for a bad record path, so the refusal gives no reason; append the data-free error text. (2026-12-24: still true.) (2026-12-24: fixed)
- [bh-mk-i17-fuzz-lock-stale] status=closed@6ba21c8 grade=M kind=supply owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#i17 :: fuzz/Cargo.lock pins mk-codec 0.4.2 (crate is 0.6.0) and fuzz-smoke.yml:81,:118 run without --locked, so fuzz dependencies float in CI; refresh the lock and add --locked (rides F-G). (2026-12-24: fixed)
- [mk-stdio-pty-rows-timeout-flake] status=closed@df310fe grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-mk57-s2-1210.md#m-2 repo=mk :: pty rows R20-R24 use timeout 2 (R26 timeout 3) around script; on a heavily loaded CI host mk may not print before the kill and the row fails; raise to 5 and keep sleep > timeout. (2026-12-24: fixed)
- [mk-clapecho-fixdoc-prior-texts] status=closed@5728acb grade=M kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-mk-clapecho-1208.md#m2 repo=mk :: FIX_mk_argv_echo_class §5 omits three prior docs that quote a superseded text: FIX_mk_fd_derive_guards.md:173, FIX_bughunt_mk.md:53, FIX_mk_deadcode_g3.md:254. (2026-12-24: fixed)
- [mk-clapecho-wording-w4-forms] status=closed@5728acb grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-mk-clapecho-1208.md#n1 repo=mk :: the MKE-W4 WORDING row omits three printed forms: --range end (not echoed), --policy-id-stub got <n> bytes without the value, --path has no steps. (2026-12-24: fixed)
- [mk-clapecho-fixdoc-site-lines] status=closed@5728acb grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-mk-clapecho-1208.md#n2 repo=mk :: FIX_mk_argv_echo_class §1 site lines are patch hunk starts (cmd/mod.rs:21 and :34 are blank, derive.rs:126 a doc comment), not the lines that print. (2026-12-24: fixed)
- [mk-row-scripts-stale-texts] status=closed@0f3145e grade=M kind=test owner=none filed=2026-12-22 src=agent-reports/build-versioning-B-1222.md repo=mk :: scripts/mk-fa-line-readers-rows.sh, mk-fe-keyed-policy-rows.sh and mk-out-writes-rows.sh are red in green mode on origin/main 2e715da1 (12, 6 and 20 rows). (2026-12-24: fixed)
- [stdio-runner-relative-bindir] status=closed@81dca8d grade=M kind=test owner=none filed=2026-12-13 src=coordinator/agent-reports/review-fixdoc-mini-md-mt-1213.md#m-1 :: design/FIX_stdio_contract.run-rows.sh (md, mk, mt, ms, mr, me) cd's into the row dir before PATH="$bindir:$PATH", so a relative BIN_DIR (e.g. target/debug) names nothing and every row silently runs the installed binary from PATH; absolutize it (`bindir=$(cd "$2" && pwd) ... || exit 2`) so a wrong or relative BIN_DIR runs the build or stops (2026-12-24: fixed)
- [stdio-runner-bash-env-preamble] status=closed@efb4c81 grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mini-mdmkmt-s1-1214.md#m-1 refs=stdio-runner-relative-bindir,stdio-fixture-bash-func-export :: design/FIX_stdio_contract.run-rows.sh (md, mk, mt at the mini heads) runs the caller's BASH_ENV in its own shell before `unset -f`, so a BASH_ENV that exports and `readonly -f`-locks a function named like the binary, or enables expand_aliases and aliases `env`, makes every row run the installed binary (false PASS); re-exec without BASH_ENV first and fail closed on `unset -f` (2026-12-24: fixed)
- [stdio-pins-no-self-test] status=closed@efb4c81 grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mini-mdmkmt-s2-1214.md#m1 repo=mnemonic-key :: no committed row asserts the stdio fixture/runner pins: under bash with no BASH_ENV (CI) deleting any one pin still passes every row; a self-test that sets fish SHELL, BASH_ENV and an exported function in its own process and checks the row env is in the report (run on mt: GREEN at head, rc 100 per deleted pin). (2026-12-24: fixed)
- [mk-stdio-replace-line-not-first] status=closed@fb9ae2e grade=M kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mk-stdio-1210.md#m-2 repo=mk :: FIX_stdio_contract D12 says mk: replaced is the first stderr line, but the --chunk-set-id warning and the partial-cosigner note print before the write. (2026-12-24: already fixed before this batch: D12 states the order)
- [bh-mk-m6-code-variant-first-string] status=closed@a6b7bd5 grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m6 :: mk decode code_variant labels the whole set by its first input string (decode.rs:51-54), so a chunked set whose last chunk is regular gives long or regular depending on input order; report mixed or per-chunk. (2026-12-24: fixed)
- [bh-mk-m7-repair-preamble-not-reingested] status=closed@a6b7bd5 grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m7 :: mk repair text output starts with "# Repair report" lines (repair.rs:544-558) that mk read verbs refuse as mixed case (no # skip in push_stripped_lines, mod.rs:475); skip # lines or print the report on stderr. (2026-12-24: fixed)
- [bh-mk-m9-correction-note-input-order] status=closed@a6b7bd5 grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m9 :: the BCH correction note and mk repair report number chunks by input order (mod.rs:218, repair.rs:170), so out-of-order input names the wrong plate chunk; use the header chunk_index or say "string i as given". (2026-12-24: fixed)
- [mkc17-validate-doc-depth1] status=closed@a6b7bd5 grade=M kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mkc17-r2.md#M-2 repo=mnemonic-key :: FIX section 3.3 validate and canonical_payload_bytes rustdoc and section 4.5 comment say depth-0 key rules only, but validate also applies the depth-1 rule (2026-12-24: fixed)
- [mk-outw-gate-pins-count] status=closed@a6b7bd5 grade=N kind=tooling owner=none filed=2026-11-24 src=coordinator/agent-reports/land-mk39-alpha-1124.md#nit repo=mk :: the mk gate script pins 552 tests (560 run); assert 0 failed instead. (2026-12-24: fixed)
- [mk-clapecho-fixdoc-ci-trigger] status=closed@a6b7bd5 grade=M kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-mk-clapecho-1208.md#m4 repo=mk :: FIX_mk_argv_echo_class §10 says the ci.yml jobs that run on a PR; ci.yml has no pull_request trigger (push to main or ci/** only), and the fmt job's ci/shared-ci.sha256 check is not listed. (2026-12-24: fixed)
- [mk-repair-group-input-zero-based] status=closed@a6b7bd5 grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-astra-a3-mk-1224.md#m6 repo=mk :: repair.rs describe_group_key says "input 0, a single string" (zero-based) while the report says "string 1 of the input" for the same string. (2026-12-24: fixed)
- [mk-comment-skip-hrp-damage-silent] status=open grade=N kind=input owner=none filed=2026-12-24 src=coordinator/agent-reports/review-astra-a3-mk-1224.md#n1 repo=mk :: a string whose leading m is damaged to # is skipped as a comment instead of refused (ruled behaviour of the # skip; recorded).
- [mk-clap-usage-group-names-hidden-flags] status=open grade=N kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-mk-minors-1224.md repo=mk :: `mk encode --json --privacy-preserving=x` (and `--force-chunked --json=x`) prints clap's whole-group usage line, which lists `--force-chunked[=<FORCE_CHUNKED>]|--force-long-code[=<FORCE_LONG_CODE>]` though neither was typed; base listed them too, so c8aa3a7's subject "clap no longer names a hidden flag" holds for tips and the two filed cases only; the repeated-flag error now shows the `[=<...>]` form as well.
- [mk-changelog-path-reason-out-of-range] status=open grade=N kind=docs owner=none filed=2026-12-24 src=coordinator/agent-reports/review-mk-minors-1224.md repo=mk :: crates/mk-cli/CHANGELOG.md says a record path that does not parse "now says why"; an out-of-range child number (`4294967000`) still gets no reason, by design.
- [mk-fuzz-smoke-paths-omit-codec-manifest] status=open grade=N kind=supply owner=none filed=2026-12-24 src=coordinator/agent-reports/review-mk-minors-1224.md repo=mk :: .github/workflows/fuzz-smoke.yml push paths omit crates/mk-codec/Cargo.toml, so a version bump that leaves fuzz/Cargo.lock stale fails on the daily cron, not on the push.
- [bh-mk-m10-gui-schema-in-vs-required] status=open grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m10 :: mk gui-schema lists encode --in as optional while forcing --xpub and --origin-path required (gui_schema.rs:126), a combination the CLI refuses (encode.rs:147-171); mnemonic-gui hides it with its own conditional; emit the exclusion in the schema. (2026-12-24: ruled: needs a shared gui-schema design first)
- [mk-stdio-j2-json-envelope-into-stdin-file] status=open grade=M kind=ux owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mk-stdio-1210.md#m-1 repo=mk :: mk encode --json --keys - --from-md1-set - < k.txt >> k.txt appends the J2 usage envelope to k.txt (J2 runs before X2, W6), where bd8541e refused X2 on stderr and left k.txt alone; same as every mk usage error under --json today. (2026-12-24: ruled: keep exit 64 and print on stderr instead of the envelope when stdout is an input)
- [mk-vectors-out-plain-write] status=open grade=N kind=tooling owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fix-ci-mk-s1-1224.md repo=mk :: mk vectors --out writes its public test vectors with std::fs::write (vectors.rs:86), outside the FIFO guard; a FIFO planted at a vector's name blocks the run. Nothing private is written. (2026-12-24: ruled: write through write_private)
- [mk-encode-path-purpose-unhardened] status=closed@cd73441a2f335ffca1f7d93c77ac437c8f5f76e0 grade=I kind=funds owner=none filed=2026-12-24 src=coordinator/agent-reports/fix-hunt-tk-2-1224.md refs=tk-path-purpose-unhardened-silent repo=mnemonic-key :: mk encode refuses a known purpose path with a lost hardening mark, at the purpose or later; --path-exact takes it.
- [mk-path-exact-help-45] status=closed@cd73441a2f335ffca1f7d93c77ac437c8f5f76e0 grade=M kind=docs owner=none filed=2026-12-24 src=coordinator/agent-reports/review-mk-68-1224.md repo=mnemonic-key :: crates/mk-cli/src/cmd/encode.rs:98 and CHANGELOG say a path with an unmarked coin type or account under 45 is refused; m/45h/0/0 is taken (rightly). Fix: add "under 45 only the purpose counts" (patch).
- [mk-path-probably-custom-middle] status=open grade=M kind=funds owner=none filed=2026-12-24 src=coordinator/agent-reports/review-mk-68-1224.md repo=mnemonic-key :: path_mark.rs:221: for a key really at m/84h/1/0h the refusal advises m/84h/1h/0h, and typing that makes a card at the wrong origin (depth and last child agree). Only a hand-chosen path has this shape (a shell takes every mark), and the text also offers --path-exact; a wording such as "Check it against the path the wallet shows" before the advice would cover it, the same in the toolkit.
- [mk-path-exact-warning-before-write] status=open grade=N kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-mk-68-1224.md repo=mnemonic-key :: encode.rs:573: with --out into a missing directory the warning says "the card is made", then exit 32 "Nothing was written".
- [mk-path-record-refusal-shell-words] status=open grade=N kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-mk-68-1224.md repo=mnemonic-key :: path_mark.rs:221: a --keys or --in record is not read by a shell, yet its refusal explains the lost mark by the shell.
- [mk-repair-path-note-no-card] status=open grade=N kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-mk-68-1224.md repo=mnemonic-key :: repair.rs:558: with two cards in one `mk repair` run the path note does not say which card.
- [mk-md-argv-ms1-unwarned] status=open grade=M kind=secret owner=none filed=2026-12-25 src=coordinator/agent-reports/review-ms-combine-1225.md repo=mnemonic-key :: mk and md give no argv warning for an ms1 string.
- [mk-bh1125-fable-m1-elided-origin-remedy] status=closed@23be855 grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-key-review-fable.md#f-m1 refs=mk-cli-md-codec-pin-unpublished repo=mk :: (2026-12-24: the remedy text (a38c9a1) and the elided-origin verify row are in. Left: the CHANGELOG entry does not mention the standard-filled case.) (2026-12-25: the crates/mk-cli/CHANGELOG.md 0.20.0 entry says a mismatch against an omitted origin now explains the replacement; test verify_missing_origin_preserves_mismatch_and_explains_recovery.)
- [mk-comment-skip-hrp-damage-silent] status=wontfix@list-sort-1225 grade=N kind=input owner=none filed=2026-12-24 src=coordinator/agent-reports/review-astra-a3-mk-1224.md#n1 repo=mk :: a string whose leading m is damaged to # is skipped as a comment instead of refused (ruled behaviour of the # skip; recorded). [moot: it follows ruling 5 of the # skip as written, review-astra-a3-mk-1224.md N1]
- [mk-record-admission-mirrored-in-md] status=wontfix@list-sort-1225 grade=M kind=tooling owner=none filed=2026-11-22 refs=md-decompose-mk-admission-mirror repo=mk :: A change to mk-cli parse_key_record (keyfile.rs) or the provable-fingerprint loop (cmd/encode.rs) updates md-cli decompose's route-2 mirror in lockstep. [merged into md-decompose-mk-admission-mirror, in the descriptor-mnemonic FOLLOWUPS]
- [mk-cli-md-codec-pin-unpublished] status=wontfix@list-sort-1225 grade=M kind=supply owner=none filed=2026-11-25 src=BugHunt-2026-11-25-fable.md#mk1,mk3 repo=mk :: (2026-12-24: mk-cli now takes md-codec 0.50.0 by git rev e78bfdbb, which reads wire v8. Owed: the md-codec crates.io release and a version pin.) [duplicate of mk-publish-needs-md-codec-on-crates]
- [mk-tie-workflow-names] status=closed@95bf759 grade=I kind=tooling owner=wallet-tie filed=2026-12-24 :: release.yml looks for --policy-id-stub in the encode help and musl-binaries.yml names md-codec e78bfdbb; both must change in the wallet tie pull request.
- [mk-tie-corpus-family-token] status=open grade=N kind=test owner=wallet-tie filed=2026-12-24 :: The corpora hold the token mk-codec 0.6 although their strings are version 1; roll it at the release and state the new hashes.
- [mk-tie-help-wording] status=open grade=M kind=ux owner=wallet-tie filed=2026-12-24 :: The help texts of --tie, --untied, --from-md1 and verify --from-md1-set have had no wording review.
- [mk-codec-version-breaking-unreleased] status=closed@f91f77ecbe674a1fd39ccdc295d49d49d0559682 grade=M kind=tooling owner=wallet-tie filed=2026-12-24 :: mk-codec says 0.8.0, a tagged release, while its Unreleased section lists breaking changes; the release step must make it 0.9.0, and then the Rust guide pins that tag in place of main.
- [mk-tests-say-stub] status=open grade=N kind=test owner=none filed=2026-12-24 :: Names in baseline_gapb.rs and channels.rs still say stub for a wallet tie.
- [mk-probable-path-later-marks] status=open grade=M kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-md-deep-read-1225.md repo=mnemonic-key :: mk encode says "The path is probably m/45h/0" for m/45/0 and does not say that a later step may have lost its mark too; md says so now.
- [stub-keyed-wallet-binding-at-mint] status=closed@7ea8fb28df285323432e6b977dfdad01270e3a72 grade=I kind=funds owner=none filed=2026-12-24 src=design/FOLLOWUPS.md#497 repo=mnemonic-key :: a card minted from a keyless md1 template carries the template id as its stub (crates/mk-cli/src/cmd/mod.rs:407-411), so two wallets of one shape share it and a foreign card can seat; needs a decision before v1.0; descriptor-mnemonic FOLLOWUPS:2350 is the same defect. (2026-12-26: mk1 version 1 wallet tie; o3-proof prints GONE with md 0.28.0, mk 0.24.0, mnemonic 0.116.0; closed at the toolkit merge.)
- [bh-mk-m8-chunk-set-id-forever-wording] status=closed@8a00708 grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m8 :: the mk encode --chunk-set-id warning speaks of mk alone and no longer of every conforming decoder; since version 1 a bundle's cards have the derived id too, so no pinned id stays silent (2026-12-25: fixed)
- [mk60-generator-family-roll] status=closed@5bd8124 grade=M kind=docs owner=mk-release-0-7-0 filed=2026-12-14 src=coordinator/agent-reports/review-mk60-1214.md#m1 refs=mk-d1-generator-family-token repo=mk :: GENERATOR_FAMILY and both corpora carry "mk-codec 0.10"; the crate version that has to follow is pre-mkb-codec-version-number (2026-12-25: fixed)
- [coin-type-refusal-path-net-overlap] status=closed@8a00708 grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fix-ci-mk-me-final-1224.md repo=mnemonic-key :: each sentence of mk's S-KEY text now holds for one case only (2026-12-25: fixed in mk)
- [mk-coin-type-key-number-is-not-the-slot] status=closed@8a00708 grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fix-ci-mk-s1-1224.md repo=mk :: mk names a key of a file "key 2 of 3 (fingerprint 73c5da0a)", a single one "the key" (2026-12-25: fixed)
- [mk-vectors-out-plain-write] status=closed@8a00708 grade=N kind=tooling owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fix-ci-mk-s1-1224.md repo=mk :: vectors --out and gen-man --out refuse a name that is not a regular file and replace a file by a rename (fill_dir.rs); not through write_private as ruled, because these public files keep the umask's mode (2026-12-25: fixed)
- [mk-path-probably-custom-middle] status=closed@8a00708 grade=M kind=funds owner=none filed=2026-12-24 src=coordinator/agent-reports/review-mk-68-1224.md repo=mnemonic-key :: the refusal of a path without marks names no path and says where to look it up (2026-12-25: fixed in mk)
- [pre-mkb-codec-version-number] status=open grade=M kind=supply owner=none filed=2026-12-25 src=agent-reports/prerelease-mk-B-1225.md refs=mk60-generator-family-roll repo=mnemonic-key :: before the release that holds branch fix/mk-batch-1225: mk-codec 0.10.0 (the corpus token is "mk-codec 0.10", the decoder refuses more, Error has a new method) and mk-cli 0.25.0; the tie landing takes 0.9.0 and 0.24.0
- [mk-miscorrection-rate-whole-card] status=open grade=M kind=docs owner=none filed=2026-12-25 src=coordinator/agent-reports/build-mk-batch-1225.md repo=mnemonic-key :: the BIP gives how often a single string with 5 and more wrong characters is read as another valid one (12 of 60000 at 93 characters); the rate for a whole card, behind the cross-chunk hash, is not measured
- [mk-corpus-no-corrected-vector] status=open grade=M kind=test owner=none filed=2026-12-25 src=coordinator/agent-reports/build-mk-batch-1225.md repo=mnemonic-key :: v0.1.json has no good vector with corrected characters (first half of m6 of prerelease-mk-A-1225); left out under the ruling that error correction is not worked on
- [mk-out-closed-stderr] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/build-mk-batch-1225.md refs=mk-out-closed-stdout repo=mnemonic-key :: with stderr closed, mk encode --out /dev/stderr exits 0 and the card is lost, as --out /dev/stdout did
- [mk-repair-report-position-from-0] status=open grade=M kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-mk-batch-1225.md repo=mnemonic-key :: the report of mk repair counts a corrected character from 0 (position 39 is the 40th after mk1), while the errors of every verb now count from 1; one plate gets two numbers for one place.
- [mk-key-rule-refusal-no-way-on] status=open grade=M kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-mk-batch-1225.md repo=mnemonic-key :: a card that breaks a key rule at depth 0 or 1 is refused by every verb with the rule alone; nothing says that no mk of version 1 writes such a card, or to make the card again from the wallet's own key, path and fingerprint.
- [mk-address-own-wallet-odd-path] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-mk-batch-1225.md repo=mnemonic-key :: a card at 45h, 48h or 87h that is tied to the single-key wallet of its own key is refused as a multisig cosigner though its tie says otherwise; and a wrong --address-type on such a tied card is answered with md address alone, not with the type that fits the tie.
- [mk-position-words-separators] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-mk-batch-1225.md repo=mnemonic-key :: the position of a wrong character is said to be counted without the blanks; hyphens and commas between groups are left out of the count too.
- [mk-out-dir-error-names-no-path] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-mk-batch-1225.md repo=mnemonic-key :: gen-man --out and vectors --out in a folder without rights or on a full disk print the io error without the name of the file or folder.
- [mk-address-several-wallets-grammar] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-mk-batch-1225.md repo=mnemonic-key :: mk address on a card of two or more foreign wallets says "the card names wallet X, Y, and that is not the ... wallet of this key alone": one wallet in the words, two in the list.
- [mk-md-argv-ms1-unwarned] status=closed@5fb02fbe grade=M kind=secret owner=none filed=2026-12-25 src=coordinator/agent-reports/review-ms-combine-1225.md repo=mnemonic-key :: mk and md give no argv warning for an ms1 string. Closed 2026-12-26: both halves are merged, mk in mnemonic-key 5fb02fbe and md in descriptor-mnemonic 8435d92f.
- [process-hardening-cmdline-sentence] status=open grade=N kind=docs owner=none filed=2026-12-25 src=coordinator/agent-reports/build-me-batch2-1225.md repo=mnemonic-key :: process_hardening.rs l.5 says that after PR_SET_DUMPABLE 0 other users cannot read /proc/PID/cmdline; measured on Linux 7.3, the file stays readable by all. The same sentence stands in mnemonic-secret crates/ms-cli/src/process_hardening.rs l.5.
- [mk-windows-program-promises-unused] status=closed@a702bb34 grade=I kind=test owner=none filed=2026-12-26 repo=mk :: the windows and macos jobs failed under -D warnings on unused imports in the program_promises test (pull request 71).
- [mk-cargo-comment-purge-block] status=open grade=N kind=docs owner=none filed=2026-12-26 src=coordinator/agent-reports/cut-history-steps-1226.md repo=mnemonic-key :: crates/mk-cli/Cargo.toml:50 says argv_warn.rs uses remedy::history_purge_block; it holds a copy.
- [mk-release-test-tag-and-hash-guards] status=open grade=M kind=test owner=none filed=2026-12-30 src=coordinator/agent-reports/rereview-drafts-V-1230.md repo=mnemonic-key :: release-signing.test.py does not see the loss of the guard on tags other than mk-cli-v*, nor of the comparison with the reproduced build's hash.
- [mk-release-tag-input-branch-first] status=open grade=N kind=supply owner=none filed=2026-12-30 src=coordinator/agent-reports/rereview-drafts-V-1230.md repo=mnemonic-key :: release.yml passes the bare tag input to actions/checkout, which prefers a branch of that name. Use refs/tags/<tag>.
