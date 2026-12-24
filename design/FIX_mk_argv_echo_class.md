# FIX_mk_argv_echo_class: `mk` never prints back the text of an argument it could not use (secret row mk-clap-error-argv-echo-class, graded Important)

Small-fix track. Repo mnemonic-key, branch `fix/mk-clapecho-1208` from main `b0a4fbe5a` (still origin/main at
authoring). Crate `mk-cli` only; no mk-codec change, no wire change, no new flag, command or user-facing type, no SPEC
sentence. Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08.

Ruling that binds (coordinator paths): `agent-reports/architect-tools-clap-echo-1208.md` (mk parts: Ruling 1-3 and 5,
Q1 mk sites, Q2 mk rows, Q3 mk rows, Patches). Its logs are `/scratch/cache/arch-tools-clapecho/logs/` (L/ below):
`L/mk-clapecho.patch` (sha256 `5f6a7636de2ad80eb6c39e41c592a86059565e5f238f9ef65baa0f44b0e9560d`, matches
`L/patch-sha256.txt`; `git apply --check` on `b0a4fbe5a` rc 0), `L/wording-rows.md`, `L/manual-lockstep.md`,
`L/usability.md`, `L/proposed-followups.md`, `L/sites-mk.txt`, `L/mk-red-noecho.log`, `L/mk-green-noecho.log`,
`L/mk-suite-green.log`. **The patch is the fix**: the builder applies it as is; every text below is what it prints.

## 1. The defect (RED evidence)

A phrase or card typed in the wrong slot reached clap, which printed it back (`error: unrecognized subcommand '<T>'`,
`unexpected argument '<T>'`, `invalid value '<T>'`), or mk-codec's HRP check, a value check or a file reader, which
printed it as an HRP, a value or a path. The lines at `b0a4fbe` that
print (not the patch's hunk starts): `crates/mk-cli/src/main.rs:114` (`e.print()` of clap's error); `src/error.rs:106`
(`CliError::Codec(InvalidHrp)` printed the text before the last `1`, a whole phrase when it has none);
`src/cmd/mod.rs:25,28,38,51,483` (`--policy-id-stub`, `--origin-fingerprint`, `--origin-path` parsers, the `--in`
reader); `src/keyfile.rs:150,169-207` (`--keys`/`--in` record reader); `src/cmd/encode.rs:775-803` (`--from-md1-set`
reader), `:537,543` (`--out` write error), `:631,637,644,654,661` (same-file refusals), `:822,825`
(`--chunk-set-id`); `src/cmd/address.rs:249,253,257` (`--range`); `src/cmd/derive.rs:130,133,139` (`--path`);
`src/format.rs:64,70` (`--separator` parser); `src/out.rs:154-157` (the `eprint!` macro now used).

RED (architect, `L/mk-red-noecho.log`, the new `tests/no_argv_echo.rs` on base): 3 run, 0 passed, 3 failed:
`phrase_shaped_arguments_are_never_printed_back_in_any_slot` 125 of 168 rows; `no_argument_mk_rejects_is_printed_back`
seed `0x1208c1a9ec42` 479 of 672 rows (each bad row "echoed true"; none exited 0 or wrote a file);
`an_error_names_the_position_or_the_flag_and_never_the_text` first row left
`"error: unrecognized subcommand 'zqhunter2abandon'\n\nUsage: mk <COMMAND>\n\nFor more information, try '--help'.\n"`.
GREEN (`L/mk-green-noecho.log`): 3 run, 3 passed; whole suite 636/636 (`L/mk-suite-green.log:643`).

## 2. Spec delta

None. A grep of `design/SPEC_*.md`, `README.md` and `docs/*.md` at `b0a4fbe` for every changed text (`invalid HRP`,
`--range expects`, `has no steps`, `invalid hex`, `exceeds the 20-bit`, `no md1 strings found`, `is unchanged.`,
`cannot write the output`, `is the same file as`, `unrecognized subcommand`, `unexpected argument`, `invalid
separator`, `io error`) finds only unrelated prose (`SPEC_mk_slip0132_acceptance.md:66` "The toolkit's mk-codec
*library* pin is unchanged."; `SPEC_mk_no_path_support.md:311` "the non-empty-path behavior is unchanged."). Exit codes
are unchanged (architect Q2: 28 documented rows, 0 rc or stdout diffs, `L/doc-compare-mk.txt`).

## 3. Texts (exact, old at `b0a4fbe` -> new as the patch prints)

DECIDED by the architect (Ruling 1-3; wording ids from `L/wording-rows.md`):

| id | site | old | new |
|---|---|---|---|
| MKE-W1 | main.rs clap error | `error: unrecognized subcommand 'zqhunter2abandon'` | `error: unrecognized subcommand at position 1 (not echoed)` |
| MKE-W1 | main.rs clap error, typo | `error: unrecognized subcommand 'decod'` + tip | `error: unrecognized subcommand at position 1 (not echoed)` + `  tip: some similar subcommands exist: 'encode', 'decode'` |
| MKE-W1 | main.rs, undeclared flag | `error: unexpected argument '--<T>' found` | `error: unexpected argument at position <i> (not echoed)` |
| MKE-W1+W3 | format.rs `--separator` | `error: invalid value 'zqhunter2' for '--separator <SEPARATOR>': invalid separator "zqhunter2"; expected ...` | `error: invalid value for '--separator <SEPARATOR>' at position 3 (not echoed): invalid separator; expected `` `space` `` (or the literal " ") -- display grouping is whitespace-only` |
| MKE-W4 | error.rs InvalidHrp | `error: invalid HRP: abandonabandon...about` | `error: invalid HRP (not echoed); an mk1 string starts with mk1` |
| MKE-W4 | address.rs `--range` | `--range expects `` `A,B` ``, got "<T>"` / `--range start "<a>": <e>` / `--range end "<b>": <e>` | `--range value (not echoed); want `` `A,B` `` / `--range start (not echoed): <e>` / `--range end (not echoed): <e>` |
| MKE-W4 | derive.rs `--path` | `--path invalid derivation path "<T>": <e>` / `--path "<T>" has no steps: ...` | `--path invalid derivation path (not echoed): <e>` / `--path has no steps: derive needs at least one step (e.g. m/0/5); the card's own key is shown by `` `mk decode` `` |
| MKE-W4 | cmd/mod.rs | `--policy-id-stub: invalid hex "<T>": <e>` / `..., got <n> bytes ("<T>")` / `--origin-fingerprint: invalid hex "<T>": <e>` / `--origin-path: invalid derivation path "<T>": <e>` | `--policy-id-stub: invalid hex (not echoed): <e>` / `--policy-id-stub: expected 4 bytes (8 hex chars), got <n> bytes` / `--origin-fingerprint: invalid hex (not echoed): <e>` / `--origin-path: invalid derivation path (not echoed): <e>` |
| MKE-W4 | encode.rs `--chunk-set-id` | `--chunk-set-id: invalid hex "<T>": <e>` / `--chunk-set-id: "<T>" exceeds the 20-bit field (max 0xfffff)` | `--chunk-set-id: invalid hex (not echoed): <e>` / `--chunk-set-id: the value (not echoed) exceeds the 20-bit field (max 0xfffff)` |
| MKE-W2 | cmd/mod.rs `--in` reader | `error: io error: --in <P>: <io error>` | `error: io error: the --in file: <io error>` |
| MKE-W2 | keyfile.rs reader | `<flag> <P>: <io error>` | `the <flag> file: <io error>` (`<flag>` is `--keys` or `--in`) |
| MKE-W2 | keyfile.rs records | `<P>:<j>: <reason>` / `<stdin>:<j>: <reason>` (parse errors and the T-REC, T-KEY2, T-ORIGIN2 set checks); `<flag> <P>: the file uses CR-only ...`; `<flag> <P>: no key records found ...`; `<flag> <P>:<n>: this line holds ...` | `<flag> file:<j>: <reason>` / `<flag> <stdin>:<j>: <reason>`; `<flag> file: the file uses CR-only ...`; `<flag> file: no key records found ...`; `<flag> file:<n>: this line holds ...` |
| MKE-W2 | encode.rs `--from-md1-set` | `--from-md1-set <P>: <io error>` / `--from-md1-set <P>:<n>: this line holds ...` / `--from-md1-set <P>: no md1 strings found ...` | `the --from-md1-set file: <io error>` / `--from-md1-set file:<n>: ...` / `--from-md1-set file: no md1 strings found ...`; with two or more uses, `file <k>` (k counts the flag's uses from 1) in place of `file` |
| MKE-W2 | encode.rs `--out` write | `mk: cannot write the output: <P>: <error>` + `. <P> is unchanged.` / `. Nothing was written.` | `mk: cannot write the output: the --out file: <error>` + `. It is unchanged.` / `. Nothing was written.` |
| MKE-W2 | encode.rs same-file (R2) | `--out <O> is the same file as --in <P>` (`--keys <P>`, `--from-md1-set <P>`, `standard input (--in -)`), ... | `the --out file is the same file as the --in file` (`the --keys file`, `the --from-md1-set file` / `file <k>`, `standard input (--in -)`), ... (rest unchanged) |
| MKE-W2 | encode.rs X3 | `--out <O> and standard output are the same file ...` | `the --out file and standard output are the same file ...` (rest unchanged) |
| MKE-W2 | encode.rs X2 | `standard output is the same file as --in <P>, ...` | `standard output is the same file as the --in file, ...` |

Unchanged on purpose (architect): `MissingRequiredArgument` and `ArgumentConflict` keep clap's own text (grammar only);
`--separator`'s retired-name reason (`separator "hyphen" was removed: ...`) quotes only one of four fixed keywords;
values already parsed as their public type (an xpub, a derivation path, `--range start <a> must be <= end <b>`) stay
shown (Ruling 5); single-character diagnostics; `--help`/`--version` (stdout, unchanged). The xprv refusal is unchanged.

**DECIDED, kept on purpose:** `mk vectors`' success line `wrote <N> vector file(s) to <DIR>`
(`crates/mk-cli/src/cmd/vectors.rs:89@b0a4fbe`) keeps the path. Reason (architect Ruling 2): a path is kept only in a
success line naming a file the tool wrote; it is the 75 help-derived and 17 structured fix-probe rows that still
"echo" (architect Q3 table), every one of them this carve-out.

**DECIDED (architect), positions:** counted on argv as typed, `mk` is 0. mk has no argv guard, so a position is always
given (Q1 "Argv guard").

**Position of a repeated token (FIX review I1):** when the rejected text also appears earlier as an accepted argument (`mk vectors --out dd dd`, an xpub pasted twice), `argv_position` takes, of the matching tokens, the first one at which the argv cut just after it fails to parse with the error's own kind, falling back to the first match; so the token clap rejected is named, not the earlier copy. Code and rows: `design/FIX_mk_argv_echo_class.I1.patch`, applied after the architect patch.

## 4. WORDING_REVIEW rows (proposed; appended to mnemonic-refugium `design/WORDING_REVIEW.md` by direct push after this PR lands)

Verbatim from `L/wording-rows.md:11-15`:

### FIX_tools_clap_echo, mk (4 wordings, MKE-W1..W4; Claude Opus 5.5 claude-opus-5-5, 2026-12-08)
- **MKE-W1** (mk clap parse error; as MSE-W1 with `mk`; same source and status): > "error: unrecognized subcommand at position 1 (not echoed)" / "error: invalid value for '--separator <SEPARATOR>' at position 3 (not echoed): invalid separator; expected `space` (or the literal \" \") -- display grouping is whitespace-only".
- **MKE-W2** (mk file named by its flag): > "error: io error: the --in file: <io error>" / "mk: cannot write the output: the --out file: <io error>. It is unchanged." (or ". Nothing was written.") / "the --out file is the same file as the --keys file, so writing the card would replace the input mk is reading. Write to a new name." / "the --out file and standard output are the same file (the same path, a symlink or a hard link), …" / record errors "--keys file:<line>: …", "--in <stdin>:<line>: …" / repeatable "--from-md1-set file <k>:<line>: …" (k counts the flag's uses from 1; a single use says "file").
- **MKE-W3** (mk value parser reason; as MSE-W3): > "invalid separator; expected `space` (or the literal \" \") -- display grouping is whitespace-only".
- **MKE-W4** (mk rejected value, never echoed): > "invalid HRP (not echoed); an mk1 string starts with mk1" / "--range value (not echoed); want `A,B`" / "--range start (not echoed): <reason>" / "--path invalid derivation path (not echoed): <reason>" / "--origin-fingerprint: invalid hex (not echoed): <reason>" / "--origin-path: invalid derivation path (not echoed): <reason>" / "--policy-id-stub: invalid hex (not echoed): <reason>" / "--chunk-set-id: invalid hex (not echoed): <reason>" / "--chunk-set-id: the value (not echoed) exceeds the 20-bit field (max 0xfffff)" / "--range end (not echoed): <reason>" / "--policy-id-stub: expected 4 bytes (8 hex chars), got <n> bytes" / "--path has no steps: derive needs at least one step (e.g. m/0/5); the card's own key is shown by `mk decode`".

(The rows quote MKE-W1's "as MSE-W1": the ms rows land with the ms FIX; the mk rows reference them by id.)

## 5. Prior rulings and texts this changes

Listed by the architect (Q2 "Prior rulings changed"), mk's two:
- (2) `crates/mk-cli/tests/from_md1_set.rs:272-275@b0a4fbe`: "the refusal must name the FILE, not just the flag"
  (asserted `stderr.contains("readme.txt")`). Now: names the `--from-md1-set file`, never its path.
- (3) `design/FIX_bh1119_mk_out_writes.md:100-102,128,135,147,170-186` (texts `<FILE>: <error>`, `. <FILE> is
  unchanged.`, `--out <OUT> is the same file as <INPUT>`, X3 `--out <OUT> and standard output ...`) and the architect
  1124 s2 ruling they came from. Now: section 3's MKE-W2 rows.

Also changed by the same patch (prior FIX texts at `b0a4fbe`, not in the architect's count; the patch decides them, so
nothing is open, but a reader of these docs meets a superseded text):
- `design/FIX_mk_fa_line_readers.md:48,68-78` (`{flag} {source}:...`, `--from-md1-set {path}:...`): the path becomes
  `file` / `file <k>`.
- `design/FIX_mk_fe_keyed_policy.md:110,122-124` (`<source>` "is the path as given, or `<stdin>`"; T-REC, T-KEY2,
  T-ORIGIN2 begin `<source>:<j>:`): now `<flag> file:<j>:` or `<flag> <stdin>:<j>:`.
- `design/FIX_mk_fd_derive_guards.md:107-109` (`--path {s:?} has no steps`, printed `--path "" has no steps`): now
  `--path has no steps`.
- `design/FIX_mk_fd_derive_guards.md:173` (row (d), `--path invalid derivation path "/": ...`): now `--path invalid
  derivation path (not echoed): ...`.
- `design/FIX_bughunt_mk.md:53` (`invalid HRP: <hrp>`): now `invalid HRP (not echoed); an mk1 string starts with mk1`.
- `design/FIX_mk_deadcode_g3.md:254` (`unexpected argument '--force-bogus' found`, with a tip naming
  `--force-long-code`): now `unexpected argument at position 2 (not echoed)`, and no tip names a hidden flag.
These docs are records and are not edited by this FIX.

## 6. Toolkit manual lockstep (builder opens the tk PR)

`mnemonic-toolkit` `docs/manual/src/40-cli-reference/44-mk-cli.md:671` at origin/master `3c0d2abe` (checked by the
author: the OLD sentence is a substring of line 671, once). From `L/manual-lockstep.md:9-11`:

OLD: A write error on `mk encode --out FILE` (a full disk, a directory that does not exist or cannot be written) prints `mk: cannot write the output: FILE: <error>`, followed by `. FILE is unchanged.` or `. Nothing was written.` when mk can see that is so, and exits 32.

NEW: A write error on `mk encode --out FILE` (a full disk, a directory that does not exist or cannot be written) prints `mk: cannot write the output: the --out file: <error>`, followed by `. It is unchanged.` or `. Nothing was written.` when mk can see that is so, and exits 32. An error names a file by its flag and never prints the text of an argument it rejected (`error: unrecognized subcommand at position 1 (not echoed)`).

No other line of 44-mk-cli.md quotes a changed text (author grep of 21 patterns, incl. `repeats line`, `CR-only`,
`carriage return`, `byte-order mark`, `invalid hex`, `20-bit`; rows 39-40 say only "naming the line", line 671's
next sentence "naming both", both still true). No flag change, so no mnemonic-gui schema mirror change. Consumers
(toolkit, gui, refugium-wallet) match none of the old texts (architect Q2).

## 7. TRACE rows (RED on base `b0a4fbe`; GREEN after the patch)

`crates/mk-cli/tests/no_argv_echo.rs` (new, 3 tests). Command for each: `cargo nextest run --locked -p mk-cli --test
no_argv_echo`. Exact-row base outputs below were run by the author on the architect's binaries
(`/scratch/cache/arch-tools-clapecho/bin/{base,fix}/mk`, first stderr line):

| row | argv | RED (base) | GREEN (rc, stderr) |
|---|---|---|---|
| E1 | `zqhunter2abandon` | 64 `error: unrecognized subcommand 'zqhunter2abandon'` | 64 `error: unrecognized subcommand at position 1 (not echoed)` + `Usage: mk <COMMAND>` + footer |
| E2 | `decod` | 64 `error: unrecognized subcommand 'decod'` | 64 as E1 + `  tip: some similar subcommands exist: 'encode', 'decode'` |
| E3 | `decode '<12-word phrase>'` | 2 `error: invalid HRP: abandonabandon…about` | 2 `error: invalid HRP (not echoed); an mk1 string starts with mk1` |
| E4 | `encode --separator zqhunter2` | 64 `error: invalid value 'zqhunter2' for '--separator <SEPARATOR>': invalid separator "zqhunter2"; …` | 64 `error: invalid value for '--separator <SEPARATOR>' at position 3 (not echoed): invalid separator; …` + footer |
| E5 | `address <K1> --range zqhunter2` | 64 ``error: --range expects `A,B`, got "zqhunter2"`` | 64 ``error: --range value (not echoed); want `A,B` `` |
| E6 | `derive <K1> --path m/zqhunter2` | 64 `error: --path invalid derivation path "m/zqhunter2": invalid child number format` | 64 `error: --path invalid derivation path (not echoed): invalid child number format` |
| E7 | `decode --in zqhunter2.txt` | 32 `error: io error: --in zqhunter2.txt: No such file or directory (os error 2)` | 32 `error: io error: the --in file: No such file or directory (os error 2)` |
| E8 | `encode --xpub <X> … --out nodir/zqhunter2` | 32 `mk: cannot write the output: nodir/zqhunter2: No such … (os error 2). Nothing was written.` | 32 `mk: cannot write the output: the --out file: No such … (os error 2). Nothing was written.` |
| E9 | `derive` | 64 clap's missing-group text (same on base and fix) | 64 unchanged (control row) |
| E10 (I1) | `vectors --out dd dd` | (new text) | 64 `error: unexpected argument at position 4 (not echoed)` + `Usage: mk vectors [OPTIONS]` + footer; the architect patch alone says position 3 |
| E11 (I1) | `help decode decode` | (new text) | 64 `error: unrecognized subcommand at position 3 (not echoed)` + `Usage: mk decode [OPTIONS] [MK1_STRINGS]...` + footer; the patch alone says 2 |
| E12 (I1) | `encode --xpub <X> --origin-fingerprint aabbccdd --origin-path "m/48'/0'/0'/2'" --policy-id-stub 11223344 <X>` | (new text) | 64 `error: unexpected argument at position 10 (not echoed)` + `Usage: mk encode [OPTIONS]` + footer; the patch alone says 3 |
| P1 | `phrase_shaped_arguments_are_never_printed_back_in_any_slot`: 6 phrase forms x 28 slots | 125 of 168 rows echo | 0 rows (each fails closed: rc != 0, no file) |
| P2 | `no_argument_mk_rejects_is_printed_back`: 24 xorshift tokens (seed `0x1208c1a9ec42`) x 28 slots | 479 of 672 rows echo | 0 rows |

E1-E9 are the one test `an_error_names_the_position_or_the_flag_and_never_the_text` (exact stderr, whole text). E10-E12 are rows of the same test, placed before the E9 row by `FIX_mk_argv_echo_class.I1.patch` (reviewer RED on the architect patch: positions 3, 2, 3; GREEN with I1: workspace 636/636, clippy and fmt rc 0).
Note for the builder: `L/mk-red-noecho.log` panics at `no_argv_echo.rs:250`, the patch's assert is at `:256`; the RED
run predates the E9 row (6 lines). E9 passes on base (author ran both binaries: identical text, rc 64), so the test
still fails on base at E1. The builder runs RED with the final file and pastes it.

## 8. Tests that change (from the patch; architect's list of 6 files is the floor)

- new `crates/mk-cli/tests/no_argv_echo.rs` (3 tests, section 7).
- `tests/bh1119_derive_guards.rs:159-173` `fd_i18_derive_refuses_empty_path`: `--path "" has no steps` -> `--path has no steps`.
- `tests/bh1119_keyed_policy.rs:203-218` helpers `t_rec`, `t_key2`, `t_origin2` (prefix `--keys file:` / `--keys <stdin>:`);
  `:390` `fe_keys_in_flag_and_stdin_same_checks` (`--in <stdin>:`).
- `tests/bh1119_line_readers.rs:38-68` helpers `kcr`, `scr`, `kbom`, `sbom`, `klb`, `slb` (new `shown`: `file` or `<stdin>`);
  `:413` `fa_control_keys_cr_only_text_unchanged` (`--keys file: the file uses CR-only …`).
- `tests/bh1119_mk_out_writes.rs`: `X3` const, `efbig`, `x1`; `bh_mk_i1_failed_replacement_preserves_old_card`,
  `i1_missing_directory_prints_the_t6_line`, `i1_json_failed_write_keeps_stdout_empty`,
  `i1_read_only_directory_refused_file_unchanged`, `i1_stdio_alias_onto_a_file_names_no_state`,
  `i6_out_same_path_as_in_refuses`, `i6_out_aliasing_source_refuses`, `i6_out_symlink_to_in_refuses`,
  `i6_out_same_file_as_keys_refuses`, `i6_out_same_file_as_md1_set_refuses`, `i6_json_out_refusal_is_an_envelope`,
  `i6_stdout_appended_to_in_refuses`, `i6_json_stdout_refusal_goes_to_stderr`, `i6_stdout_truncating_in_refuses`,
  `i6_json_out_stdout_appended_to_in_refuses`, `i6_json_out_names_in_and_stdout_appends_to_it`,
  `i6_json_usage_error_never_appends_to_in`.
- `tests/from_md1_set.rs:262-275` `from_md1_set_with_no_md1_lines_is_refused_naming_the_file` (prior ruling 2).
- unit test in `src/format.rs:111-118` (`e.contains` -> `e.0.contains`; the reason is now `clap_text::Reason`).

## 9. Build order

1. Branch is this one (`fix/mk-clapecho-1208`, worktree `/scratch/cache/fix-mk-clapecho-1208/wt`). Add the test file alone: `git -C <wt> apply --include='crates/mk-cli/tests/no_argv_echo.rs' /scratch/cache/arch-tools-clapecho/logs/mk-clapecho.patch`, then apply the I1 patch's test hunk: `git -C <wt> apply --include='crates/mk-cli/tests/no_argv_echo.rs' design/FIX_mk_argv_echo_class.I1.patch`; run RED (section 7), paste.
2. Apply the rest: `git -C <wt> apply --exclude='crates/mk-cli/tests/no_argv_echo.rs' /scratch/cache/arch-tools-clapecho/logs/mk-clapecho.patch`, then `git -C <wt> apply --exclude='crates/mk-cli/tests/no_argv_echo.rs' design/FIX_mk_argv_echo_class.I1.patch` (FIX review M3: a plain `git apply` after step 1 fails); `cargo +1.95.0 fmt --all`; GREEN.
3. Gate (section 10), then PR. The tk manual PR (section 6) opens with it; neither merges without the other.
4. Order across repos (architect): ms, then mk, then md; ms and mk are independent and may run in parallel. No file is
   shared with ms or md.
5. After merge: direct-push the WORDING_REVIEW rows (section 4) to mnemonic-refugium and the FOLLOWUPS lines (section 12).

## 10. Gate (builder, final head, each run once to a file, then grep)

The jobs in `.github/workflows/ci.yml` run on pushes to `main` or `ci/**`, on `mk-cli-v*` and `mk-codec-v*` tags, daily by schedule, and on manual dispatch. There is no pull request trigger. Run `fmt` (`cargo +1.95.0 fmt --check --all`;
`bash ci/docs-only.test.sh`; `sha256sum --check --strict ci/shared-ci.sha256`; `bash ci/code-docs-check.test.sh`; `bash ci/code-docs-check.sh`; `cd design && sha256sum
-c display-grouping-vectors.tsv.sha256`); `build` (`cargo build --workspace`; `cargo nextest run --locked --workspace
--no-fail-fast`; `cargo nextest run --locked -p mk-codec --features gen-vectors --no-fail-fast`; `cargo clippy --locked
-p mk-codec --features gen-vectors --all-targets -- -D warnings`; `cargo test --workspace --doc`; `cargo clippy
--workspace --all-targets -- -D warnings`) on 1.85 and stable; `vectors-roundtrip` (CI builds it `--release`; locally
the debug binary, then the corpus diff); `freebsd-compile-gate` (`cargo check --target x86_64-unknown-freebsd -p
mk-cli`); `musl-check`. Or green CI on the head. The architect's run covered fmt, clippy (workspace), nextest 636/636,
doc and build only; the gen-vectors pair, code-docs-check, vectors-roundtrip, freebsd and musl are the builder's to
show. Never `--release` locally.

## 11. Review class

`coordinator/scripts/review-class.sh <wt> b0a4fbe5a` on the patch (applied in a scratch commit, then reset): C (10
files under `crates/mk-cli/src/`) + D (6 test files); REVIEW line "one Sonnet slice". **Class A by judgement**: every
change is holder-facing refusal text, and the change closes a secret-handling class (a phrase typed in the wrong slot
reaching stderr); the script's class A list sees only mr paths. The s1 review runs the probes the architect ran
(help-derived, structured, slot; `L/fix-tpl-mk.log`, `L/fix-echo-*.log`) on the built binary and confirms every
remaining row is the `vectors` carve-out.

## 12. FOLLOWUPS (listed; not appended here)

No new mk line. The architect's toolkit line covers this FIX's manual lockstep and is closed by the tk PR's GREEN
(followups-lint rc 0, run by the author):

- [tk-manual-clapecho-lockstep] status=owed-to-build grade=M kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-tools-clap-echo-1208.md repo=toolkit :: the toolkit manual quotes the old --out texts of ms (43-ms.md:933), mk (44-mk-cli.md:671) and md (42-md.md:827,829); each changes in lockstep with its tool's clap-echo PR (exact old/new in the architect's logs/manual-lockstep.md).

## 13. Secret row closed

`mk-clap-error-argv-echo-class` (grade I, repo mnemonic-key, at `crates/mk-cli/src/main.rs:101@b0a4fbe`): closed when
this PR merges with P1 and P2 at 0 rows. Out of class by ruling and not closed here: none in mk (md's
`md-file-content-echo` is md's).

## 14. Open (STOP, for the coordinator)

- **CHANGELOG (decided by the coordinator 2026-12-08, Q1).** Under `crates/mk-cli/CHANGELOG.md` `## [Unreleased]` add a `### Changed` heading and the bullet `- **Usage and file errors no longer print argument text** (MKE-W1..W4). A usage error names the argument's position, not its text; a file error names the file by its flag. Exit codes are unchanged.` The 0.19.0 bullet (`:166`) is history and stays.

## 15. Coverage map (ruling -> rows)

| ruling (architect) | rows |
|---|---|
| R1 clap error by position, declared names only, tip kept | E1, E2, E4, P1/P2 slots `{T}`, `help {T}`, `--{T}`, `encode --{T}`, `address {K} --count/--network {T}`, `derive {K} --index {T}` |
| R1 missing group keeps clap's text | E9 |
| R2 file named by its flag | E7, E8, P1/P2 slots `decode/inspect/address --in`, `encode --keys`, `--from-md1-set`, `--out nodir/{T}`; bh1119_* and from_md1_set rows (section 8) |
| R3 rejected value not echoed | E3, E5, E6, P1/P2 slots `decode/inspect/verify/repair {T}`, `--range`, `--path`, `--origin-*`, `--policy-id-stub`, `--chunk-set-id`, `--xpub`, `--from-md1` |
| R3 parser reason kept only as `Reason` | E4; `format.rs` unit test |
| R2 carve-out (`vectors` success line) | none in P1/P2 (not a slot); s1 probe review |
| fail closed (rc != 0, no file) | P1, P2 |
