# FIX_in_dash_stdin: `mk <verb> --in -` and `mk encode --from-md1-set -` read stdin (§6j J1; closes bh-mk-I7)

Small-fix track. Repo mnemonic-key, branch `fix/in-dash-stdin-1208` from main `2180902`. Crate `mk-cli` only.
No new flag, verb or exit code; no wire change.
Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08.

Sources that bind:
- Brian 2026-12-08 (coordinator `memory/in-dash-is-stdin-1208.md`): `-` is stdin for every input-file flag in
  every tool; a file literally named `-` is `./-`. It decides mn-regrade Q3 and bug-hunt bh-mk-I7
  (`design/FOLLOWUPS.md` `[bh-mk-i7-in-dash]`, M).
- mnemonic-engrave `design/SPEC_constellation_cli_uniformity.md` §6j **J1** at `54ec8838` (branch
  `design/me-stdio-6j-1208`). Deviation-table row 2 of coordinator `agent-reports/architect-stdio-contract-1208.md`
  §B ("mk, decode, inspect, verify, `--in -`, rc 32").
- Input: coordinator `agent-reports/recon-in-dash-stdin-1208.md` (mk rows, §2, FIX-mk).

Scope boundary: J1 only. J2 (refusing two stdin readers, exit 64: `mk decode - -`, `--in - -`, `--keys -` with
`--from-md1-set -`) is deviation row 9 and goes to the later `design/FIX_stdio_contract.md`; §2 D2 says what those
commands do in between, and why nothing reads an empty stream into a value meanwhile. J3, J4 and J6 likewise.

Toolchain: `$HOME/.cargo/bin` first in PATH, the `rust-toolchain.toml` pin, `--locked`, `cargo nextest run`,
never `--release`.

**No STOP is open.**

## 1. The defect (measured at 2180902)

`crates/mk-cli/src/cmd/mod.rs:487-489` `read_mk1_strings` reads `--in` with `std::fs::read_to_string(path)`, so on
decode, inspect, verify, address, derive and repair `--in -` exits 32: `error: io error: the --in file: No such
file or directory (os error 2)` (R1-R8). `cmd/encode.rs:785` `read_md1_set` does the same for each
`--from-md1-set`: `error: io error: the --from-md1-set file: No such file or directory (os error 2)` (R10, R11).
`mk encode --in -` and `--keys -` already read stdin (`keyfile.rs:144`), as does the positional `-`.

## 2. The rule (decided here; every point is in a RED row)

D1. `--in -` (exactly `-`) on decode, inspect, verify, address, derive and repair reads stdin through the same
    branch as the positional `-` (same per-line strip, same texts and exits; R1-R6). Empty stdin with no other
    string: `error: expected at least one mk1 string (positional, via --in FILE, or via stdin with '-')`, exit 2,
    as `mk decode - < /dev/null` (R8). Any other value, `./-` included, is a path (R9).
D2. `--in -` and the positional `-` together read stdin ONCE: the `consumed_stdin` flag of `read_mk1_strings`
    covers `--in -` too, so a later positional `-` is skipped exactly as a second positional `-` is today
    (`mod.rs:499`). `mk decode --in - - < card.txt` prints what `mk decode - < card.txt` prints (R7). J2 later
    refuses it (exit 64) together with today's `mk decode - -`; until then it names one stream once, and no read
    is empty.
D3. `--from-md1-set -` (any one of the repeats) reads stdin with the same line rules as a file. In its messages
    the set is named `stdin` where a file is named `file` / `file <k>` (`md1_set_name`): e.g. `error:
    --from-md1-set stdin: no md1 strings found (every line that does not start with `md1` is skipped, so check
    the path and that the file holds `md encode` output)`, exit 2 (R11). A second stdin reader in the same
    `mk encode` (`--keys -`, `--in -`, another `--from-md1-set -`) gets an empty stream and is refused with exit 2 by its own
    empty-input text (`--from-md1-set stdin: no md1 strings found …` or `<flag> <stdin>: no key records found …`)
    (the md1 sets are read first, `encode.rs:250`, before the key records, `encode.rs:295`; an empty
    set is refused, never bound as nothing). J2 replaces this with the exit-64 refusal.
D4. `refuse_output_that_is_an_input` (`encode.rs:618`): a `--from-md1-set -` is `Endpoint::Stdin`, named
    `standard input (--from-md1-set -)`, as `--in -`/`--keys -` are (`encode.rs:628-631`).
D5. Help: one sentence added to seven doc comments (§3.2).

## 3. Changes

### 3.1 Code

- `crates/mk-cli/src/cmd/mod.rs` `read_mk1_strings`: `in_file == Some("-")` reads stdin (the positional branch's
  read and `push_stripped_lines`) and sets `consumed_stdin` (its declaration, now at mod.rs:492 after the `--in` block, moves above line 487);
  any other value is read as today. The doc comment's
  second paragraph, old (matches once) "`\"-\"` may appear as any positional value but is processed once across the
  list. `--in` is read FIRST so a mixed invocation has one obvious order," -> new "`\"-\"` may appear as any
  positional value, or as `--in -`, but stdin is read once across them (§6j J1). `--in` is read FIRST so a mixed
  invocation has one obvious order,".
- `crates/mk-cli/src/cmd/encode.rs` `read_md1_set`: `path == "-"` reads stdin; the caller passes `"stdin"` as the
  name for a `-` entry, else `md1_set_name(k, n_sets)` as today. A stdin read error maps with
  `CliError::reading("the --from-md1-set stdin", &e)` (error.rs:180), giving `the --from-md1-set stdin: …`.
- `crates/mk-cli/src/cmd/encode.rs:637-640` (the `--from-md1-set` loop of `refuse_output_that_is_an_input`): `-`
  pushes `Endpoint::Stdin` and `standard input (--from-md1-set -)`.

### 3.2 Help text (`--help`)

| file | old (matches once) | new |
|---|---|---|
| `cmd/decode.rs:28` | `/// transcribed in grouped form re-ingests. SPEC §6b.` | `/// transcribed in grouped form re-ingests. `-` reads stdin; a file named `-` is `./-`. SPEC §6b.` |
| `cmd/inspect.rs:35`, `cmd/verify.rs:31`, `cmd/address.rs:32`, `cmd/derive.rs:32`, `cmd/repair.rs:78` | same old | same new |
| `cmd/encode.rs:73` | `/// -- and bind their stubs exactly as repeated `--from-md1` does. SPEC §10.` | `/// -- and bind their stubs exactly as repeated `--from-md1` does. `-` reads stdin; a file named `-` is `./-`. SPEC §10.` |

`mk gui-schema` carries no help text (measured: 0 matches), so the mnemonic-gui mirror is unchanged; no flag is
added or renamed.

### 3.3 Spec delta

mk's own specs define no `--in`/`--from-md1-set` stdin rule (`grep -n -- '--in' design/SPEC*.md`: no rule
sentence; `SPEC_mk_derive_address.md` names `--in` only as an input). The rule is the constellation spec's §6b and
§6j J1. No mk spec text changes.

### 3.4 CHANGELOG (`crates/mk-cli/CHANGELOG.md`, under `## [Unreleased]`; add a `### Fixed` heading after the `### Changed` block)

"- **`--in -` and `--from-md1-set -` read stdin** (§6j J1, bh-mk-I7). `--in -` on decode, inspect, verify,
address, derive and repair, and `mk encode --from-md1-set -`, used to open a file named `-` and exit 32. A file
named `-` is `./-`."

## 4. Holder-visible changes

| command | today | after |
|---|---|---|
| `mk {decode,inspect,verify,address,derive,repair} --in -` | exit 32, `error: io error: the --in file: No such file or directory (os error 2)` | as the positional `-` (D1) |
| `mk decode --in - -` | exit 32 | as `mk decode -` (D2) |
| `mk encode … --from-md1-set -` | exit 32, `error: io error: the --from-md1-set file: …` | reads stdin (D3) |
| an empty `--from-md1-set -` | exit 32 | exit 2, `error: --from-md1-set stdin: no md1 strings found (…)` (new subject word `stdin`) |
| `--help` of seven verbs | §3.2 old | §3.2 new |

## 5. RED rows

Run under `bash -c` in a fresh empty directory with the base binaries (`cargo build --locked --bins` at 2180902)
first on PATH (runner: coordinator-side `/scratch/cache/fix-in-dash-1208/run-rows.sh`; rows: the committed
`design/FIX_in_dash_stdin.rows.tsv`, exact bytes). `card.txt` is §6j's fixture (`mk encode --xpub <BIP-32 test
vector 1 master xpub> --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000`), made inside each
row. An `O` row is today's positional form; its R row equals it after the fix (stdout, stderr, exit).

| row | command | RED (today) | GREEN |
|---|---|---|---|
| R1 | `mk decode --in - < card.txt` | exit 32, ENOENT | = O1 (exit 0) |
| R2 | `mk inspect --in - < card.txt` | exit 32 | = O2 |
| R3 | `mk verify --in - < card.txt` | exit 32 | = O3 (`OK: mk1 string(s) decode cleanly …`) |
| R4 | `mk address --in - < card.txt` | exit 32 | = O4 (exit 2, `--address-type required …`: the card was read) |
| R5 | `mk derive --index 0 --in - < card.txt` | exit 32 | = O5 (`child_fingerprint:    0d1c9c02`) |
| R6 | `mk repair --in - < card.txt` | exit 32 | = O6 |
| R7 | `mk decode --in - - < card.txt` | exit 32 | = O1 (D2) |
| R8 | `mk decode --in - < /dev/null` | exit 32 | = O8 (exit 2, `error: expected at least one mk1 string …`) |
| R9 | `cp card.txt ./-; mk decode --in ./- …` | exit 0 (pin) | unchanged |
| R10 | `printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh \| mk encode --xpub <x> … --from-md1-set -` | exit 32 | = O10 (`--from-md1-set m.txt`; exit 0, two mk1 lines) |
| R11 | `mk encode … --from-md1-set - < /dev/null` | exit 32 | exit 2, `error: --from-md1-set stdin: no md1 strings found (every line that does not start with `md1` is skipped, so check the path and that the file holds `md encode` output)` (O11 with `file` -> `stdin`) |
| R12 | `printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > m.txt; mk encode --xpub <x> --origin-fingerprint 3442193e --origin-path m --from-md1-set - < m.txt >> m.txt; echo "exit=$?"; wc -l < m.txt` | exit=32, `error: io error: the --from-md1-set file: No such file or directory (os error 2)`, 1 | exit=8, stderr `error: standard output is the same file as standard input (--from-md1-set -), so the card would go into the file mk reads its input from. A > redirect empties that file before mk starts, so check that it still holds what you expect. Write to a new name.`, 1 (D4) |
| R13 | `for v in decode inspect verify address derive repair encode; do mk "$v" --help 2>/dev/null; done \| grep -c 'a file named `-` is `./-`'` | prints 0 (exit 1) | prints 7 (D5) |

RED rows run: 13 R rows plus 9 O rows (22), as printed, on 2180902. Output in the appendix.

## 6. Tests

New file `crates/mk-cli/tests/in_dash_stdin.rs`, one test per row, named exactly: `in_dash_r1_decode_reads_stdin`,
`in_dash_r2_inspect_reads_stdin`, `in_dash_r3_verify_reads_stdin`, `in_dash_r4_address_reads_stdin`,
`in_dash_r5_derive_reads_stdin`, `in_dash_r6_repair_reads_stdin`, `in_dash_r7_in_dash_and_dash_read_once`,
`in_dash_r8_empty_stdin_text`, `in_dash_r9_dot_slash_dash_is_a_file`, `in_dash_r10_from_md1_set_reads_stdin`,
`in_dash_r11_from_md1_set_empty_stdin_names_stdin`, `in_dash_r13_help_names_dash`. Plus
`in_dash_r12_md1_set_dash_is_stdin_endpoint` (an integration test in the same file: R12 as printed, with stdin and
stdout both opened on one regular file m.txt; asserts exit 8, the stderr line above exactly, and m.txt unchanged).
No unit test is added and `refuse_output_that_is_an_input` keeps its signature.
Tests that change: none. `tests/bh1119_mk_out_writes.rs:413` and `tests/bh1119_keyed_policy.rs:390` use
`encode --in -`, which already reads stdin; unchanged.

## 7. Manual lockstep

`docs/manual/src/40-cli-reference/44-mk-cli.md` (the `--in` rows and `--from-md1-set`) belongs to the toolkit FIX
doc (mnemonic-toolkit `design/FIX_in_dash_stdin.md` §M-mk).

## 8. Records

WORDING_REVIEW (to log): W1 the help sentence "`-` reads stdin; a file named `-` is `./-`." (shared); W2 mk's
`--from-md1-set stdin` subject word (D3).

FOLLOWUPS (direct-pushed after merge; none in this PR), closing bh-mk-I7 at the GREEN commit:
- `- [bh-mk-i7-in-dash] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#i7 :: mk decode/address/derive --in - reads a file named - (mod.rs:441), while encode --in/--keys - read stdin (keyfile.rs:114); align after Q3. (2026-12-08: --in - and --from-md1-set - read stdin, FIX_in_dash_stdin, §6j J1.)`

SECRET none (mk1 and md1 are public; `--in -` failed closed).

## 9. Gate

The repo's full CI on the GREEN head (fmt, clippy, nextest `--locked`, docs and mutation jobs), plus the 13 rows
re-run on the GREEN binary.

## Appendix: RED run at 2180902 (verbatim runner output; each stream capped at 12 lines)

```
### R1
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000 > card.txt 2>/dev/null; mk decode --in - < card.txt
exit=32
--- stdout
--- stderr
error: io error: the --in file: No such file or directory (os error 2)
### O1
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000 > card.txt 2>/dev/null; mk decode - < card.txt
exit=0
--- stdout
xpub:                xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8
origin_fingerprint:  3442193e
origin_path:         
policy_id_stubs:     00000000
chunks:              2 (long)
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R2
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000 > card.txt 2>/dev/null; mk inspect --in - < card.txt
exit=32
--- stdout
--- stderr
error: io error: the --in file: No such file or directory (os error 2)
### O2
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000 > card.txt 2>/dev/null; mk inspect - < card.txt
exit=0
--- stdout
xpub:                xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8
origin_fingerprint:  3442193e
xpub_fingerprint:    3442193e
origin_path:         
policy_id_stubs:     00000000
chunks:              2
  chunk[0]:           long (BCH variant)
  chunk[1]:           regular (BCH variant)
chunk_set_id:        572cc (stamped)
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R3
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000 > card.txt 2>/dev/null; mk verify --in - < card.txt
exit=32
--- stdout
--- stderr
error: io error: the --in file: No such file or directory (os error 2)
### O3
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000 > card.txt 2>/dev/null; mk verify - < card.txt
exit=0
--- stdout
OK: mk1 string(s) decode cleanly (and any --xpub / --origin-* / --policy-id-stub / --from-md1 inputs match)
--- stderr
### R4
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000 > card.txt 2>/dev/null; mk address --in - < card.txt
exit=32
--- stdout
--- stderr
error: io error: the --in file: No such file or directory (os error 2)
### O4
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000 > card.txt 2>/dev/null; mk address - < card.txt
exit=2
--- stdout
--- stderr
error: --address-type required: cannot infer an address type from card origin  (only canonical single-sig account paths m/{44,49,84,86}'/<coin>'/<account>' auto-infer)
### R5
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000 > card.txt 2>/dev/null; mk derive --index 0 --in - < card.txt
exit=32
--- stdout
--- stderr
error: io error: the --in file: No such file or directory (os error 2)
### O5
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000 > card.txt 2>/dev/null; mk derive --index 0 - < card.txt
exit=0
--- stdout
parent_xpub:          xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8
parent_origin_path:   
relative_path:        m/0/0
child_xpub:           xpub6AvUGrnEpfvJ8L7GLRkBTByQ9uBvUHp9o5VxHrFxhvzV4dSWkySpNaBoLR9FpbnwRmTa69yLHF3QfcaxbWT7gWdwws5k4dpmJvqpEuMWwnj
child_fingerprint:    0d1c9c02
depth:                2
network:              mainnet
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R6
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000 > card.txt 2>/dev/null; mk repair --in - < card.txt
exit=32
--- stdout
--- stderr
error: io error: the --in file: No such file or directory (os error 2)
note: `mk repair` is deprecated and will be removed in a later release; use `mnemonic repair`, which takes the same mk1 strings and exits the same way.
### O6
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000 > card.txt 2>/dev/null; mk repair - < card.txt
exit=0
--- stdout
mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm
mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx
--- stderr
note: stdout is watch-only — public keys only, cannot spend
note: `mk repair` is deprecated and will be removed in a later release; use `mnemonic repair`, which takes the same mk1 strings and exits the same way.
### R7
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000 > card.txt 2>/dev/null; mk decode --in - - < card.txt
exit=32
--- stdout
--- stderr
error: io error: the --in file: No such file or directory (os error 2)
### R8
$ mk decode --in - < /dev/null
exit=32
--- stdout
--- stderr
error: io error: the --in file: No such file or directory (os error 2)
### O8
$ mk decode - < /dev/null
exit=2
--- stdout
--- stderr
error: expected at least one mk1 string (positional, via --in FILE, or via stdin with '-')
### R9
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000 > card.txt 2>/dev/null; cp card.txt ./-; mk decode --in ./- 2>/dev/null | head -n 2
exit=0
--- stdout
xpub:                xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8
origin_fingerprint:  3442193e
--- stderr
### R10
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --from-md1-set -
exit=32
--- stdout
--- stderr
error: io error: the --from-md1-set file: No such file or directory (os error 2)
### O10
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > m.txt; mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --from-md1-set m.txt
exit=0
--- stdout
mk1qpu3gapqqsq52a6af56yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqx8tl2uk0m0724n2s
mk1qpu3gapp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushpwg5w3mctk64g2g4jc0er
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R11
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --from-md1-set - < /dev/null
exit=32
--- stdout
--- stderr
error: io error: the --from-md1-set file: No such file or directory (os error 2)
### O11
$ mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --from-md1-set /dev/null
exit=2
--- stdout
--- stderr
error: --from-md1-set file: no md1 strings found (every line that does not start with `md1` is skipped, so check the path and that the file holds `md encode` output)
### R12
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > m.txt; mk encode --xpub xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8 --origin-fingerprint 3442193e --origin-path m --from-md1-set - < m.txt >> m.txt; echo "exit=$?"; wc -l < m.txt
exit=0
--- stdout
exit=32
1
--- stderr
error: io error: the --from-md1-set file: No such file or directory (os error 2)
### R13
$ for v in decode inspect verify address derive repair encode; do mk "$v" --help 2>/dev/null; done | grep -c 'a file named `-` is `./-`'
exit=1
--- stdout
0
--- stderr
```
