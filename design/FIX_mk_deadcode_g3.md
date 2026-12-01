# FIX_mk_deadcode_g3: dead-code sweep mk-1, `mk encode --force-chunked` / `--force-long-code`

Small-fix track. Repo mnemonic-key, branch `fix/mk-deadcode-g3`, base `origin/main` e46c208
("FOLLOWUPS: records batch 3 (12-01 reviews)"). Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-01.
Review class A by judgement (holder-facing help, error text and GUI form; section 8).

Inputs (decided; not re-ruled here): coordinator `handoffs/dead-code-sweep-handoff-1201.md` row mk-1
(L95: "Make it work or refuse and hide; remove `--force-long-code`") and its group table row 3 (L190:
"mk-1 (silent no-op flag: refuse and hide)"); the coordinator brief `briefs/author-fix-dc-mk-1201.md`
(both flags hidden from help and gui-schema and REFUSED when given, error names the flag and says it
has no effect, md's `--force-long-code` refusal is the precedent for text shape and exit code);
`CLI-Consistency-2026-11-25.md` L61-64@e46c208 ("A flag that does nothing should be hidden from
`--help` (and from `gui-schema`) until it does something, so the GUI does not offer it either").

## 1. Defect (still open at e46c208; rows in section 5 run and seen)

- `crates/mk-cli/src/cmd/encode.rs` L91-98@e46c208 declares `force_chunked` and `force_long_code`
  (`#[arg(long)]`, help "(Reserved for v0.2; mk-codec auto-dispatches today.)"). Nothing reads
  either field: `git grep -n 'force_chunked\|force_long_code' -- crates/mk-cli crates/mk-codec`
  @e46c208 prints only L94 and L98. So `mk encode --force-chunked` exits 0 with the same card as
  without the flag (row (a)); the holder asked for chunked output and silently got a single string.
  `--force-long-code` is the same (row (b)).
- Both flags appear in `mk encode --help` (row (c)) and in `mk gui-schema` (row (d)), so
  mnemonic-gui renders both as checkboxes (`src/schema/mk.rs` L226-245@9e611a2) that do nothing.
- mk-codec chooses the layout itself: `crates/mk-codec/src/string_layer/pipeline.rs` L60@e46c208
  (`if bytecode.len() <= SINGLE_STRING_LONG_BYTES` single string, else chunked) and the module doc
  L16 (regular vs long BCH code "is auto-selected"). There is no codec entry point that forces
  either, so "make it work" is not a small fix; the ruling is refuse and hide.

## 2. Decided behaviour

1. `mk encode --force-chunked` and `mk encode --force-long-code` are refused: exit 64 (USAGE),
   nothing on stdout, and stderr exactly one line (mk's `error: ` prefix, `error.rs` L361@e46c208):
   - `error: --force-chunked has no effect: mk encode picks single-string or chunked output from the card's size; drop the flag`
   - `error: --force-long-code has no effect: mk encode picks the regular or long BCH code from the card's size; drop the flag`
2. Under `--json` the refusal is mk's existing JSON error envelope on stdout (`main.rs` L190-196,
   `error.rs` L190-201@e46c208): `"kind": "UsageError"`, `"message"` the text above without
   `error: `, `"exit_code": 64`; exit 64. (Unchanged machinery; only the message is new.)
3. The check is the FIRST statement of `cmd::encode::run` (`encode.rs` L125@e46c208), before the
   `--privacy-preserving`/`--origin-fingerprint` check and before any `--in`, `--keys` or
   `--from-md1-set` file is read, so a missing input file never turns it into an input error (row (f)).
4. Both flags given: the refusal names `--force-chunked` only (row (e)).
5. Both flags are hidden (`#[arg(long, hide = true)]`): absent from `mk encode --help` and `-h`
   (row (c)), from `mk gui-schema` (row (d); `gui_schema.rs` L84@e46c208 already skips every hidden
   arg, so `CLI_ONLY_FLAGS` L122 is untouched and handoff row mk-3 is not affected) and from
   `mk gen-man` pages (clap_mangen omits hidden args).
6. Without either flag, `mk encode` is byte-for-byte unchanged (the existing suite covers it).

DECIDED (beyond the ruling, one line each):
- D1. `--force-long-code` stays in the parser, hidden and refusing. Removing it would leave clap's
  own `error: unexpected argument '--force-long-code' found` (exit 64 via `main.rs` L124), which
  cannot name the flag "has no effect"; a hidden arg is the only way clap can refuse with that text.
  (Seen: section 5 row (b) on the GREEN scratch edit.)
- D2. Exit 64 (USAGE), judged from the command line before any input is read: md's
  `refuse_force_long_code` precedent (`crates/md-cli/src/cmd/encode.rs` L89-99@a4dbd413,
  `tests/exit_codes.rs` L107-110@a4dbd413 "a usage error is 64 before any input file is read").
- D3. Error text shape: md's precedent says what md does instead ("md1 is regular-code-only
  (payloads >400 bits are chunked)"); mk's names the flag, says it has no effect, says what mk does
  instead and how to proceed ("drop the flag"), as the brief asks.
- D4. Both flags given names `--force-chunked` (source order; one refusal line, not two).
- D5. The doc comments on the two hidden fields are rewritten (they no longer reach any holder, but
  a later reader must not think the flags are reserved for future use); text in section 3.1.
- D6. Extra rows (e) both flags, (f) before input, (g) `--json` pin decisions 2-4.

## 3. Text delta (exact)

### 3.1 `crates/mk-cli/src/cmd/encode.rs` (this PR)

Old (L91-98@e46c208):

```
    /// Force chunked output even when single-string would fit. (Reserved for v0.2;
    /// mk-codec auto-dispatches today.)
    #[arg(long)]
    pub force_chunked: bool,

    /// Force long-code BCH variant. (Reserved for v0.2; mk-codec auto-dispatches today.)
    #[arg(long)]
    pub force_long_code: bool,
```

New:

```
    /// Hidden and refused (exit 64): mk-codec picks single-string or chunked
    /// output from the card's size and cannot be forced. Kept in the parser
    /// only so the refusal can name the flag (dead-code sweep mk-1).
    #[arg(long, hide = true)]
    pub force_chunked: bool,

    /// Hidden and refused (exit 64): mk-codec picks the regular or long BCH
    /// code from the card's size and cannot be forced. Kept in the parser
    /// only so the refusal can name the flag (dead-code sweep mk-1).
    #[arg(long, hide = true)]
    pub force_long_code: bool,
```

And at the top of `pub fn run(args: EncodeArgs)` (L125), before the existing first `if`, a check
that returns `CliError::UsageError` with the section 2 texts (without `error: `), `--force-chunked`
checked first. Holder-visible result: section 2.

Help delta (`mk encode --help` at e46c208, L44-48 of its output; `-h` L26-29 carries the same
flag and help lines without the blank lines): these entries

```
      --force-chunked
          Force chunked output even when single-string would fit. (Reserved for v0.2; mk-codec auto-dispatches today.)

      --force-long-code
          Force long-code BCH variant. (Reserved for v0.2; mk-codec auto-dispatches today.)
```

are removed (with their blank separator lines); nothing else in the help changes.

### 3.2 `crates/mk-cli/CHANGELOG.md` (this PR)

Under `## [Unreleased]` (L10@e46c208), new text:

```
### Changed

- **`mk encode --force-chunked` and `--force-long-code` are refused** (exit 64)
  instead of silently doing nothing, and are hidden from `mk encode --help`,
  `gen-man` and `gui-schema`. mk-codec has always chosen single-string or
  chunked output, and the regular or long BCH code, from the card's size; the
  flags never changed a card. The error names the flag:
  `error: --force-chunked has no effect: mk encode picks single-string or chunked output from the card's size; drop the flag`
  (and the `--force-long-code` equivalent). Dead-code sweep row mk-1.
```

### 3.3 Not changed

`gui_schema.rs` (`CLI_ONLY_FLAGS` L122 untouched; hidden args already skipped at L84), mk SPEC and
BIP (neither names the flags: `git grep -n 'force-chunked\|force-long-code' -- design/SPEC* bip`
@e46c208 is empty), `CLI-Consistency-2026-11-25.md` (a dated report, not edited). The `md encode
--force-chunked` mentions in `tests/from_md1_set.rs` L23, L127 and `tests/template_id_stub.rs` L55
are md's flag, which works, and stay.

## 4. Lockstep (other repos; exact old and new)

Ordering: (1) this mk PR merges; (2) an mk-cli release carries it; (3) the mnemonic-gui PR that moves
`pinned-upstream.toml`'s mk-cli tag (today `mk-cli-v0.18.0`, L85@9e611a2) to that release carries 4.2
IN THE SAME COMMIT as the repin: the GUI's `schema_mirror.rs::mk_schema_flag_names_match_help_text`
set-diffs schema flag names against the pinned `mk encode --help`, so the repin without the drop
fails ("only in schema"), and the drop without the repin fails the other way; a mnemonic-gui release
then carries it. (4) ONE toolkit commit moves BOTH `scripts/install.sh` pins, mk-cli (L61@70d5e587,
today `mk-cli-v0.18.0`) to the step (2) release and mnemonic-gui (L64@70d5e587, today
`mnemonic-gui-v0.64.0`) to the step (3) release, and carries 4.1. install.sh installs the GUI beside
the CLIs and the GUI runs whatever `mk` is first on PATH, so moving the mk-cli pin alone would install
a GUI whose encode form still offers both checkboxes beside an mk that refuses them. Until (4),
install.sh installs mk-cli v0.18.0, which accepts both flags (a no-op), so no installed GUI sends a
flag its installed mk refuses. (5) The toolkit
GUI-manual PR that moves the manual-gui pinned gui-render to a mnemonic-gui release carrying 4.2
carries 4.3 (its `verify-examples-gui` gate regenerates `transcripts/gui/` and the inventory from
the pinned GUI, so it cannot land earlier).

### 4.1 Toolkit CLI manual, mnemonic-toolkit `docs/manual/src/40-cli-reference/44-mk-cli.md` (step 4)

Remove L44-45@70d5e587:

```
| `--force-chunked` | force chunked output (reserved; codec auto-dispatches) |
| `--force-long-code` | force long-code BCH variant (reserved; codec auto-dispatches) |
```

and after the paragraph that ends "must be non-empty)." (L51-52@70d5e587) add a paragraph:

```
`--force-chunked` and `--force-long-code` are refused (exit 64) and no longer
listed in `mk encode --help`: mk always picks single-string or chunked output,
and the regular or long BCH code, from the card's size, so neither flag ever
changed a card.
```

### 4.2 mnemonic-gui `src/schema/mk.rs` (step 3)

Delete the two `FlagSchema` entries L226-245@9e611a2 (`name: "--force-chunked"` … `help: "Force
chunked encoding for testing."` and `name: "--force-long-code"` … `help: "Force long-code encoding
for testing."`), and in the usage comment L63-72 delete line L64 `//            [--force-chunked]`
and change L72 `//            [--force-long-code] [--json]\`` to `//            [--json]\``.
In the same commit, regenerate the form screenshot the drop changes:
`GUI_SNAPSHOTS=1 WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 UPDATE_SNAPSHOTS=1 cargo test --locked --test gui_form_snapshots`
rewrites `tests/snapshots/forms/mk-encode.png` (829x704 to 829x620, the two checkbox rows gone) and
no other committed PNG; commit it (the `*.new.png` files are gitignored).

### 4.3 GUI manual, mnemonic-toolkit `docs/manual-gui/` (step 5)

- `src/70-mk/73-encode.md`: delete L39-40@70d5e587 (the `--force-chunked` and `--force-long-code`
  bullets) and the two sections L153-166@70d5e587 (`## \`--force-chunked\` {#mk-encode-force-chunked}`
  through the end of `## \`--force-long-code\` {#mk-encode-force-long-code}`'s paragraph "…The flag
  remains in the schema for forward-compatibility.").
- `src/90-appendices/92-flag-index.md`: delete L305-306@70d5e587
  (`[\`--force-chunked\`](#mk-encode-force-chunked) ·` and `[\`--force-long-code\`](#mk-encode-force-long-code) ·`).
- `tests/expected_gui_schema_inventory.json`: delete the two mk `encode` objects L445-456@70d5e587
  (`"name": "--force-chunked"` and `"name": "--force-long-code"`), as regenerated by the pinned GUI.
- `transcripts/gui/mk-encode.gui`: delete L14-15@70d5e587 (`--force-chunked … [ ] off`,
  `--force-long-code … [ ] off`), as regenerated.
- `figures/gui/mk-encode.png`: replace with the pinned mnemonic-gui release's
  `tests/snapshots/forms/mk-encode.png` (byte copy; lint step 9 verify-figures-gui byte-compares them).
- Not changed: `src/30-tour/33-help-icons-and-deep-links.md` L90 (`--force-chunked` there is md's
  checkbox, which stays), and every `md-encode` reference.

## 5. Rows

RED test file: `crates/mk-cli/tests/dc_mk1_force_flags.rs` (Appendix A), test names = row names.
Command: `cargo nextest run --locked -p mk-cli --test dc_mk1_force_flags --build-jobs 6 -j 6`.

Signet/testnet fixture (public material only): `T=tpubDC9Go1KDateW3gS8VXZ6DD1Xu7PgoTdPcf1MX9Z6qVLiHbaeDJ78swPyuQ8YQY19QjtrzkfkZSXwqCcb7XArtid1iLq8Vy55Ydfm4giZh6X`
(mk-cli's `V15_84_TEST`, as `tests/single_print.rs` L17), and
`A="encode --xpub $T --origin-fingerprint 73c5da0a --origin-path m/84'/1'/0' --policy-id-stub deadbeef"`.

### 5.1 By hand at e46c208 (`mk` built from origin/main, `cargo build --locked -p mk-cli`)

`mk $A`, `mk $A --force-chunked` and `mk $A --force-long-code` each print, byte for byte the same:

```
mk1qpr4pypqqsqaatd7aaeutks2zvzrtp70zqsrqra95kj6tfd95kj6tfd95kj6tfd95kj6tfd95kj6tfd95kj6tfd955pp5xtght5le5r5mgsp
mk1qpr4pypp0ftfaywm7czcz5yu0ly5d5gq8dsv0hhg22v48rdkx56n34v4wsw5yjwwwverz9nwfh7gc
note: stdout is watch-only — public keys only, cannot spend
exit=0
```

(the two mk1 lines on stdout, the note on stderr). `mk encode --help | grep -n force` prints
`44:      --force-chunked` and `47:      --force-long-code`; `mk gui-schema`'s `encode` flags include
`--force-chunked` and `--force-long-code`; `mk encode --in /nonexistent/mk-dc-mk1/missing.txt
--policy-id-stub deadbeef --force-chunked` prints `error: io error: --in /nonexistent/mk-dc-mk1/missing.txt:
No such file or directory (os error 2)` and exits 32.

### 5.2 Rows (Appendix A), RED at e46c208, every row seen failing for its stated reason

| Row | Test | Expected after the fix | RED at e46c208 (seen) |
|---|---|---|---|
| (a) | `force_chunked_is_refused` | `mk $A --force-chunked`: exit 64, stdout empty, stderr exactly `error: --force-chunked has no effect: mk encode picks single-string or chunked output from the card's size; drop the flag` | FAIL: exit 0, stdout the two mk1 lines of 5.1, stderr the watch-only note |
| (b) | `force_long_code_is_refused` | `mk $A --force-long-code`: exit 64, stdout empty, stderr exactly `error: --force-long-code has no effect: mk encode picks the regular or long BCH code from the card's size; drop the flag` | FAIL: exit 0, the same card |
| (c) | `encode_help_lists_neither_force_flag` | `mk encode --help` and `-h`: exit 0, neither flag named | FAIL: `encode --help lists --force-chunked` |
| (d) | `gui_schema_lists_neither_force_flag` | `mk gui-schema` `encode` flags name neither | FAIL: flags list includes `"--force-chunked", "--force-long-code"` |
| (e) | `both_force_flags_name_force_chunked` | `mk $A --force-long-code --force-chunked`: as (a) | FAIL: exit 0, the same card |
| (f) | `force_flags_refused_before_input_is_read` | `mk encode --in /nonexistent/mk-dc-mk1/missing.txt --policy-id-stub deadbeef <flag>` for each flag: exit 64, stdout empty, stderr the flag's line | FAIL: exit 32, `error: io error: --in /nonexistent/mk-dc-mk1/missing.txt: No such file or directory (os error 2)` |
| (g) | `force_flag_refusal_in_json_mode` | `mk $A --json <flag>`: exit 64, stdout one JSON object with `error.kind` `UsageError` and `error.message` the flag's text | FAIL: exit 0, stdout `{"chunk_count":2,"code_variant":"long","mk1_strings":[…]…}` |

RED run: `7 tests run: 0 passed, 7 failed, 0 skipped` (nextest summary, e46c208 plus Appendix A only).

### 5.3 GREEN (seen; scratch edit = Appendix B, reverted, not committed)

With Appendix B applied to e46c208 and Appendix A added: `cargo nextest run --locked --workspace
--build-jobs 6 -j 6` printed `633 tests run: 633 passed, 0 skipped`, all 7 rows PASS;
`cargo clippy --locked -p mk-cli --all-targets -- -D warnings` exit 0; `cargo +1.95.0 fmt --all
-- --check` exit 0 (Appendix A is the rustfmt'd text). `mk gen-man --out DIR` then writes no page
naming `force` (`grep -l force DIR/*` exit 1).

D1 evidence (GREEN binary): an argument clap does not know, `mk encode --force-bogus`, prints

```
error: unexpected argument '--force-bogus' found

  tip: a similar argument exists: '--force-long-code'

Usage: mk encode [OPTIONS]

For more information, try '--help'.
```

and exits 64: clap's fixed text, which cannot say "has no effect". So a removed `--force-long-code`
would be refused without naming why; it stays in the parser, hidden. Observed side effect: clap's
"similar argument" tip still names a hidden arg (above). Following the tip gives the section 2
refusal, so it misleads no one into a silent no-op; not fixed here (section 9).

## 6. Tests that change

- New: `crates/mk-cli/tests/dc_mk1_force_flags.rs` (Appendix A, 7 tests).
- No existing test changes: no test names either flag (`git grep -n 'force_chunked\|force-chunked\|force_long_code\|force-long-code' -- crates/mk-cli/tests`@e46c208 prints only md's flag in
  `from_md1_set.rs` L23, L127 and `template_id_stub.rs` L55); `gui_schema.rs` and `gen_man.rs`
  assert no flag count for `encode`. The GREEN run (5.3) ran the whole workspace suite unchanged: 633 passed.

## 7. Files the build changes

`crates/mk-cli/src/cmd/encode.rs`, `crates/mk-cli/CHANGELOG.md`, new
`crates/mk-cli/tests/dc_mk1_force_flags.rs`. Other repos: section 4.

## 8. Review class

`review-class.sh` keys on mnemonic-refugium paths, so it reports `crates/mk-cli/src/cmd/encode.rs`
as C (other production). Overridden upward to A (holder-facing text): the change is a help listing,
a new refusal text and a GUI form control. Not B: no card, key or address output changes (decision 6).
Review: Opus executed advice review (run every printed command on the signet fixture) plus Sonnet
tests-can-fail against mutation survivors.

## 9. FOLLOWUPS (listed in the author's report, not appended here)

Proposed, in `followups-format.md` form (`followups-lint.py` exit 0). The first goes to this repo's
`design/FOLLOWUPS.md`; the second and third to mnemonic-gui and mnemonic-toolkit, tracking the
section 4 steps that cannot land with this PR.

```
- [mk-clap-tip-hidden-flag] status=open grade=N kind=ux owner=none filed=2026-12-01 src=design/FIX_mk_deadcode_g3.md#5.3 :: A mistyped mk encode flag (e.g. --force-bogus) gets clap's tip "a similar argument exists: '--force-long-code'", naming a hidden flag that is refused; following it gives the refusal, so harmless.
- [gui-mk-force-flags-drop] status=open grade=M kind=ux owner=none filed=2026-12-01 src=mnemonic-key:design/FIX_mk_deadcode_g3.md#4.2 repo=gui :: In the commit that moves the mk-cli pin to the first release refusing mk encode --force-chunked/--force-long-code, delete both FlagSchema entries and the usage-comment mentions from src/schema/mk.rs and regenerate tests/snapshots/forms/mk-encode.png (GUI_SNAPSHOTS=1 WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 UPDATE_SNAPSHOTS=1 cargo test --locked --test gui_form_snapshots); schema_mirror and the snapshots job fail otherwise; then cut a GUI release.
- [tk-manual-mk-force-flags] status=open grade=M kind=docs owner=none filed=2026-12-01 src=mnemonic-key:design/FIX_mk_deadcode_g3.md#4.1 repo=tk :: In ONE commit move both scripts/install.sh pins, mk-cli to the release refusing mk encode --force-chunked/--force-long-code and mnemonic-gui to the release that drops both checkboxes, drop both rows from 44-mk-cli.md and add the refusal paragraph; with the manual-gui gui-render repin past the GUI drop, update 73-encode.md, 92-flag-index.md, the inventory JSON, mk-encode.gui and figures/gui/mk-encode.png.
```

## 10. Gate

The repo's CI jobs on the PR head (`.github/workflows/ci.yml` L69-558@e46c208: `build`,
`build-nightly`, `fmt`, `vectors-roundtrip`, `freebsd-compile-gate`, `musl-check`); locally
`cargo nextest run --locked --workspace --build-jobs 6 -j 6`, `cargo clippy --locked --workspace --all-targets -- -D warnings`
and `cargo +1.95.0 fmt --all -- --check`.

## Appendix A: `crates/mk-cli/tests/dc_mk1_force_flags.rs`

```rust
//! Dead-code sweep row mk-1 (`design/FIX_mk_deadcode_g3.md`): `mk encode
//! --force-chunked` and `--force-long-code` were parsed and never read, so
//! `--force-chunked` silently did nothing. Both are now hidden from `--help`
//! and `gui-schema` and refused (exit 64) with a message naming the flag,
//! before any input is read (md's `--force-long-code` precedent).
//!
//! Test data: the testnet account xpub `single_print.rs` uses (m/84'/1'/0',
//! master fingerprint 73c5da0a). Public material only.

use std::process::Command;

use assert_cmd::cargo::CommandCargoExt;
use serde_json::Value;

const TPUB: &str = "tpubDC9Go1KDateW3gS8VXZ6DD1Xu7PgoTdPcf1MX9Z6qVLiHbaeDJ78swPyuQ8YQY19QjtrzkfkZSXwqCcb7XArtid1iLq8Vy55Ydfm4giZh6X";
const STUB: &str = "deadbeef";
const MSG_FC: &str = "--force-chunked has no effect: mk encode picks single-string or chunked output from the card's size; drop the flag";
const MSG_FLC: &str = "--force-long-code has no effect: mk encode picks the regular or long BCH code from the card's size; drop the flag";
const MISSING: &str = "/nonexistent/mk-dc-mk1/missing.txt";

fn mk(args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::cargo_bin("mk")
        .expect("mk binary")
        .args(args)
        .output()
        .expect("run mk");
    (
        o.status.code(),
        String::from_utf8(o.stdout).expect("utf8 stdout"),
        String::from_utf8(o.stderr).expect("utf8 stderr"),
    )
}

fn encode(extra: &[&str]) -> (Option<i32>, String, String) {
    let mut args = vec![
        "encode",
        "--xpub",
        TPUB,
        "--origin-fingerprint",
        "73c5da0a",
        "--origin-path",
        "m/84'/1'/0'",
        "--policy-id-stub",
        STUB,
    ];
    args.extend_from_slice(extra);
    mk(&args)
}

fn assert_refused(extra: &[&str], msg: &str) {
    let (code, out, err) = encode(extra);
    assert_eq!(
        code,
        Some(64),
        "{extra:?}: exit; stdout={out:?} stderr={err:?}"
    );
    assert!(out.is_empty(), "{extra:?}: nothing on stdout; got {out:?}");
    assert_eq!(err, format!("error: {msg}\n"), "{extra:?}: stderr");
}

/// RED (a): `--force-chunked` is refused, not silently ignored.
#[test]
fn force_chunked_is_refused() {
    assert_refused(&["--force-chunked"], MSG_FC);
}

/// RED (b): `--force-long-code` is refused, not silently ignored.
#[test]
fn force_long_code_is_refused() {
    assert_refused(&["--force-long-code"], MSG_FLC);
}

/// RED (e): both flags given: the refusal names `--force-chunked` (the first
/// checked), once.
#[test]
fn both_force_flags_name_force_chunked() {
    assert_refused(&["--force-long-code", "--force-chunked"], MSG_FC);
}

/// RED (f): judged from the command line before any input is read, so a
/// missing `--in` file does not turn the usage error into an input error.
#[test]
fn force_flags_refused_before_input_is_read() {
    for (flag, msg) in [("--force-chunked", MSG_FC), ("--force-long-code", MSG_FLC)] {
        let (code, out, err) = mk(&["encode", "--in", MISSING, "--policy-id-stub", STUB, flag]);
        assert_eq!(code, Some(64), "{flag}: exit; stderr={err:?}");
        assert!(out.is_empty(), "{flag}: stdout {out:?}");
        assert_eq!(err, format!("error: {msg}\n"), "{flag}: stderr");
    }
}

/// RED (g): under `--json` the refusal is mk's JSON error envelope on stdout
/// (kind `UsageError`, exit 64) and carries the same message.
#[test]
fn force_flag_refusal_in_json_mode() {
    for (flag, msg) in [("--force-chunked", MSG_FC), ("--force-long-code", MSG_FLC)] {
        let (code, out, err) = encode(&["--json", flag]);
        assert_eq!(
            code,
            Some(64),
            "{flag}: exit; stdout={out:?} stderr={err:?}"
        );
        let v: Value = serde_json::from_str(&out).expect("stdout is one JSON object");
        assert_eq!(v["error"]["kind"], Value::from("UsageError"), "{flag}: {v}");
        assert_eq!(v["error"]["message"], Value::from(msg), "{flag}: {v}");
    }
}

/// RED (c): `mk encode --help` and `-h` list neither flag.
#[test]
fn encode_help_lists_neither_force_flag() {
    for h in ["--help", "-h"] {
        let (code, out, _) = mk(&["encode", h]);
        assert_eq!(code, Some(0), "{h}");
        for flag in ["--force-chunked", "--force-long-code"] {
            assert!(!out.contains(flag), "encode {h} lists {flag}:\n{out}");
        }
    }
}

/// RED (d): `mk gui-schema` lists neither flag under `encode`.
#[test]
fn gui_schema_lists_neither_force_flag() {
    let (code, out, _) = mk(&["gui-schema"]);
    assert_eq!(code, Some(0));
    let v: Value = serde_json::from_str(&out).expect("JSON");
    let encode = v["subcommands"]
        .as_array()
        .expect("subcommands")
        .iter()
        .find(|s| s["name"] == "encode")
        .expect("encode subcommand");
    let names: Vec<&str> = encode["flags"]
        .as_array()
        .expect("flags")
        .iter()
        .map(|f| f["name"].as_str().expect("name"))
        .collect();
    for flag in ["--force-chunked", "--force-long-code"] {
        assert!(
            !names.contains(&flag),
            "gui-schema encode lists {flag}: {names:?}"
        );
    }
}
```

## Appendix B: the GREEN scratch edit (against e46c208; section 3.1 as a patch)

```diff
diff --git i/crates/mk-cli/src/cmd/encode.rs w/crates/mk-cli/src/cmd/encode.rs
index c23020c..f74a4cb 100644
--- i/crates/mk-cli/src/cmd/encode.rs
+++ w/crates/mk-cli/src/cmd/encode.rs
@@ -88,13 +88,16 @@ pub struct EncodeArgs {
     #[arg(long)]
     pub privacy_preserving: bool,
 
-    /// Force chunked output even when single-string would fit. (Reserved for v0.2;
-    /// mk-codec auto-dispatches today.)
-    #[arg(long)]
+    /// Hidden and refused (exit 64): mk-codec picks single-string or chunked
+    /// output from the card's size and cannot be forced. Kept in the parser
+    /// only so the refusal can name the flag (dead-code sweep mk-1).
+    #[arg(long, hide = true)]
     pub force_chunked: bool,
 
-    /// Force long-code BCH variant. (Reserved for v0.2; mk-codec auto-dispatches today.)
-    #[arg(long)]
+    /// Hidden and refused (exit 64): mk-codec picks the regular or long BCH
+    /// code from the card's size and cannot be forced. Kept in the parser
+    /// only so the refusal can name the flag (dead-code sweep mk-1).
+    #[arg(long, hide = true)]
     pub force_long_code: bool,
 
     /// Pin the 20-bit `chunk_set_id` (hex, `0x` prefix optional) instead of
@@ -123,6 +126,20 @@ pub struct EncodeArgs {
 
 /// Run `mk encode`.
 pub fn run(args: EncodeArgs) -> Result<u8> {
+    if args.force_chunked {
+        return Err(CliError::UsageError(
+            "--force-chunked has no effect: mk encode picks single-string or chunked output \
+             from the card's size; drop the flag"
+                .into(),
+        ));
+    }
+    if args.force_long_code {
+        return Err(CliError::UsageError(
+            "--force-long-code has no effect: mk encode picks the regular or long BCH code \
+             from the card's size; drop the flag"
+                .into(),
+        ));
+    }
     if args.privacy_preserving && args.origin_fingerprint.is_some() {
         return Err(CliError::UsageError(
             "--privacy-preserving and --origin-fingerprint are mutually exclusive".into(),
```
