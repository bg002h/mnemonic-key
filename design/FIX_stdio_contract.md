# FIX_stdio_contract: mk stdio contract (§6j J2, J3, J4, J6, J8, J10)

Small-fix track. Repo mnemonic-key, branch `fix/stdio-contract-mk-1210` from main `bd8541e` (mk-cli
0.20.0-dev). Crate `mk-cli`. No new flag, verb or exit code. No wire or codec change.
Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-10.

Sources that bind:
- mnemonic-engrave `design/SPEC_constellation_cli_uniformity.md` §6j, the script contract (`### 6j` at line
  1444), at master `79bda83a`. The §6j text last changed at `506fdbdb`. §6h governs path quoting. Rules used:
  J2, J3, J4, J6, J8, J10. The reference for §6h quoting is me's `shell_word`
  (`crates/me-cli/src/main.rs:2104` at `79bda83a`).
- Coordinator `agent-reports/architect-stdio-contract-1208.md` §D item 4 (mk) and its §B rows 9, 13, 20, 29, 35
  and 43.
- Precedents for the same contract: descriptor-mnemonic `design/FIX_stdio_contract.md` (md#99, `53579873`) and
  mnemonic-secret `design/FIX_stdio_contract.md` (ms#72). md's structure, its `<J2p>` form (review I-1: a J2
  remedy must be followable as printed) and its rows runner are followed here. So is ms's J10 tip (its D11).

**Scope.** This fix covers:
- J2, two `-` (architect row 9);
- J6, `--out -` (row 29);
- J4, a BOM on the mk1 readers (row 20);
- J3, the terminal hint (row 13);
- J10, the leading-dash remedy (row 43);
- J8, in==out and the replace notice (row 35), for mk's one file writer, `mk encode --out`.

**Dropped:** none. Every row was re-measured on `bd8541e` and is still open (§1).

**Out of scope:**
- Anything that needs `--passphrase-exact` or a passphrase-ask remedy. mk reads no passphrase, so J4's
  passphrase clauses and J12 do not reach mk.
- J4's joined-lines notice. mk's readers take many strings or records, one per line, and never join lines.
- J9 path printing, which is not an mk row.
- `mk vectors --out` and `mk gen-man --out`. They name a directory, while J6 and J8 name `--out FILE`. R44 and R45
  pin them.

**Ruling (Brian, 2026-12-09, verbatim):** "A user must be able to see a seed they type anywhere and everywhere.
Otherwise they will make a mistake." mk reads no seed, but the rule holds for every typed input here. No mk read
turns echo off, and this fix adds no discard on any read. R26 pins that a typed mk1 string stays visible.

## 1. The defect (measured at bd8541e)

Rows refer to §5. The full output is in the appendix.

- **J2.**
  - `mk decode - - < card.txt` exits 0 and reads stdin once, silently dropping the second `-`. So do `inspect`,
    `verify`, `derive` and `repair` (R1, R3, R4, R6, R7), and `mk decode --in - -` (R2). `mk address - -` exits 2
    on its address-type check after the same single read (R5).
  - With a literal first, `mk decode "$C1" - -` exits 2 with `error: chunked-header malformed: received 3 chunks,
    header declares total_chunks = 2` (R8). The second `-` adds nothing, and the argv C1 is taken beside stdin's
    C1 and C2.
  - `mk encode --keys - --from-md1-set - < k.txt` exits 2 with `error: --from-md1-set stdin: no md1 strings found
    (…)`. The md1-set read empties stdin before the key records are read (R9, R10, R17). Two `--from-md1-set -`
    fail the same way (R11, R18).
- **J3.** Every stdin read at a terminal waits with no line (R20-R24, R28: 0). This covers `mk decode -`,
  `mk verify --in -`, `mk derive --index 0 -`, `mk encode --keys -`, `mk encode --in -` and
  `mk encode --from-md1-set -`.
- **J4.**
  - One leading UTF-8 BOM fails the mk1 readers with exit 2 and `error: invalid HRP (not echoed); an mk1 string
    starts with mk1`. This happens on stdin (R30, R32) and in an `--in` file (R31).
  - The key-record and md1-set readers already remove it (R35, R36, pins). CRLF and blank lines already work
    (R37).
- **J6.** `mk encode --out -` writes a 0600 file named `-` and leaves stdout empty. This happens alone (R40), with
  `--json` (R41) and with `--keys -` (R42).
- **J8.**
  - Replacing an existing `--out` file prints nothing (R50, R51, R53-R58, R65).
  - `mk encode --keys - --out k.txt < k.txt` is refused with exit 8 and `error: the --out file is the same file as
    standard input (--keys -), …` (R60), as is `--from-md1-set - --out m.txt < m.txt` (R67). §6j J8 says `-` is
    never the same file as an output.
  - The in==out refusals already hold (R59, R64).
- **J10.** A value that begins with `-` after a value-taking option exits 64 with `error: unexpected argument at
  position <n> (not echoed)`, the usage and the footer, and no remedy (R70, R71, R73, R76, R77).

Re-measured on `bd8541e` (ruling 1 of the brief). All six architect rows are still open:
- Row 9: R1, `mk decode - - < card.txt` exits 0 and prints the decode.
- Row 20: R30, exit 2, `invalid HRP`.
- Row 13: R20 prints 0.
- Row 29: R40 prints `a file ./- exists`.
- Row 35: R50 prints 0.
- Row 43: R70 prints 0.

None is dropped.

## 2. The rule (decided here; every point is in a RED row)

mk's error path prints `error: <message>` on stderr, or a JSON envelope on stdout under `--json` (`main.rs`
`emit_error`). Every refusal below is a `CliError::UsageError` (exit 64) printed that way. §6j's `<tool>: ` prefix
therefore reads `error: ` on mk's refusals, as ms's J6 refusal does (W1). The non-error lines (the hint and the
replace notice) carry `mk: `.

There are two J2 texts:
- `<J2>` is `error: <A> and <B> both read stdin, and stdin can be read once. Give `-` to one of them and a file to
  the other.`. This is the §6j J2 text. It is used where both places take a file: `mk encode`'s `--keys`/`--in`
  and `--from-md1-set` (D3).
- `<J2p>` is `error: <A> and <B> both read stdin, and stdin can be read once. Give `-` once.`. It is md's form, used
  for every pair that holds an mk1 positional (D1).

An mk positional is an mk1 string, never a file name. So "a file to the other" cannot be followed there: the file
would be read as an mk1 string. For the pair of `--in` and a positional, only one of the two assignments works, so
the §6j text would mislead half the time. The remedy `mk decode - < card.txt` exits 0 (R12).

### J2 two `-`

D1. `cmd::read_mk1_strings` is the reader behind `decode`, `inspect`, `verify`, `address`, `derive` and `repair`.
    It refuses with `<J2p>` and exit 64 before anything is read when two or more of its stdin places are `-`.
    - The places, in order, are `--in` (when its value is exactly `-`), then each positional value that is
      exactly `-`.
    - `<A>` and `<B>` name the first two such places. `--in` is named `--in`. A positional is named by its place
      among all the positional values: `the first positional`, `the second positional`, and so on.
    - Ordinals use the words `first` to `tenth`, then the numeral with its English suffix (`11th`, `12th`, `13th`,
      `21st`, `22nd`, `23rd`, `101st`, `111th`), as md does.
    - Example (R1): `error: the first positional and the second positional both read stdin, and stdin can be read
      once. Give `-` once.`.
    - R2 `--in - -` gives `--in and the first positional`.
    - R8 `"$C1" - -` gives `the second positional and the third positional`.
    - R16 `--in - "$C1" -` gives `--in and the second positional`.

    Stdout is empty, apart from the envelope under `--json` (R19). On `mk repair` the deprecation note follows on
    stderr, as it follows every repair error today (R7).

    The check runs right after the existing "no channel named" check (exit 64) and before the first read. The
    silent "ignore additional `-`" branch goes away. A single `-` reads stdin as today (R12).
D2. A J2 refusal on the mk1 readers comes before any hint (R27) and before any read. On `address` it also comes
    before the address-type check (R5), because that check needs the card.
D3. `mk encode` refuses with `<J2>` and exit 64 when two or more of its stdin places are `-`.
    - The places, in order, are the key source (`--in` or `--keys`, which are mutually exclusive), then each
      `--from-md1-set` value.
    - The key source is named by its flag.
    - With one `--from-md1-set` it is named `--from-md1-set`. With two or more, each is named `the <ordinal>
      --from-md1-set` by its place among all the `--from-md1-set` values.
    - Rows:
      - R9 gives `error: --keys and --from-md1-set both read stdin, …`.
      - R10 gives `--in and --from-md1-set`.
      - R11 gives `the first --from-md1-set and the second --from-md1-set`.
      - R17 (`--from-md1-set m.txt --from-md1-set -`) gives `--keys and the second --from-md1-set`.
      - R18 gives `the second --from-md1-set and the third --from-md1-set`.

    Order:
    - The check runs immediately before `refuse_output_that_is_an_input` (`encode.rs:220`), after every existing
      usage check of `run`. So `--in - --keys -` keeps its mutual-exclusion text (R14).
    - It runs before the same-file guard, because mk's usage errors come before its refusals
      (FIX_bh1119_mk_out_writes R2). So `--keys - --from-md1-set - --out k.txt < k.txt` gives 64 and leaves
      `k.txt` alone (R15).
    - The remedy reads stdin once (R13).
D4. The texts hold only flag names, ordinals and `-`. They contain no argument text.

### J3 terminal hint

D5. Each stdin read whose stdin is a terminal (`std::io::IsTerminal`) first prints one stderr line, then reads.
    There is no refusal and the exit code is unchanged. The line is
    `mk: reading <what> from stdin — end with Ctrl-D. (Or give it with <flag> FILE.)`:

    | read | <what> | <flag> | rows |
    |---|---|---|---|
    | mk1 strings: `read_mk1_strings` (`-` or `--in -`) | `the mk1 strings, one per line,` | `--in` | R21, R22, R28 |
    | key records: `keyfile::read_key_records` (`mk encode --keys -` or `--in -`) | `the key records, one per line,` | the flag given (`--keys` or `--in`) | R20, R23 |
    | md1 sets: `encode::read_md1_set` (`--from-md1-set -`) | `the md1 strings, one per line,` | `--from-md1-set` | R24 |

    Every mk stdin read has a file flag, so every line ends with the `(Or give it with … FILE.)` sentence.
    - Off a terminal nothing is printed (R25).
    - The terminal is not touched, so what is typed is shown (R26, the brief's ruling 3).
    - A J2 refusal comes before any hint (R27: the one line is `<J2p>`).
    - The line is written with `eprintln!`. It holds no input.

### J4 BOM

D6. `read_mk1_strings` removes one leading U+FEFF from the text it reads from stdin and from an `--in` file, before
    it splits lines.
    - The removal is a borrowed `strip_prefix` slice of the read buffer, as `read_md1_set` and
      `read_key_records` already do. It makes no second copy (brief ruling 4).
    - A BOM-led input prints exactly what the same input without the BOM prints (R30 = O30, R31 = O31,
      R32 = O32).
    - A second BOM is kept and fails as today (R33). A BOM in an argument is not removed (R34).
    - CRLF and blank lines are unchanged (R37). No notice is printed for a removed BOM.
    - The key-record and md1-set readers are unchanged (R35, R36, pins).

### J6 `--out -`

D7. `mk encode --json --out -` is refused with exit 64 and the message `--out - and --json both write to stdout;
    give --out FILE, or leave out --out.`.
    - Under `--json` the refusal is the envelope on stdout, like every mk usage error with `--json`. Stderr is
      empty. No file is written (R41).
    - It is the first check in `encode::run`.
D8. Otherwise `--out -`, whose value is exactly the one byte `-`, is "no `--out`". `run` maps it to `None` before
    every other use of `out_file`.
    - Stdout, every stderr line and the exit code are those of the same command without `--out` (R40 = O40,
      R42 = O42). No file is written.
    - The stdout-same-file check (X2) therefore applies as it does without `--out`.
D9. `./-` is the file named `-` (R43, pin). `mk vectors --out -` and `mk gen-man --out -` keep making a directory
    named `-` (R44, R45, pins: DIR, not FILE).

### J8 same file, replace notice

D10. `-` is never the same file as an `--out` path. In `refuse_output_that_is_an_input`, the X1 check
     (`same_file(Endpoint::Path(out), &inputs)`) leaves out every `Endpoint::Stdin` input, unless `--out` names a
     standard stream.
     - "Names a standard stream" means `stdio_alias_of(out)` is `Some`. This is the private test in
       mnemonic-io-lib `write.rs` that `write_private` uses, copied into mk-cli as md did.
     - So `mk encode --keys - --out k.txt < k.txt` reads the records, replaces `k.txt` with the card, prints D11's
       line and exits 0 (R60). `--from-md1-set - --out m.txt < m.txt` does the same (R67). This reverses today's
       exit-8 refusal for those commands, as §6j J8 says.
     - Kept, with today's texts and exit 8:
       - an `--out` that names stdin's own stream, against stdin (R63: `--out /dev/stdin`);
       - a path-named input that is the `--out` file (R59, and R64: `--keys /dev/stdin` is `Endpoint::Path`);
       - X2, a redirected stdout that is stdin's file (R66);
       - X3.

     This is a logged narrowing (W7): `--keys /dev/stdin --out F < F` keeps exit 8, while `--keys -` replaces F.
     `[mk-out-stream-alias-macos]` is untouched.
D11. Replace notice. `mk: replaced <path>` is printed on stderr when both of these hold:
     - before the write, `--out` names an existing regular file: `std::fs::metadata(path)` is a file, so a symlink
       to a regular file counts. This is checked only when `stdio_alias_of(path)` is `None` (brief ruling 5), so a
       regular file under `/dev/shm` is noticed like any other (R65);
     - `write_private` then succeeds.

     The exit code is unchanged.

     `<path>` is the path as given, quoted as §6h quotes a path, by a new `shell_word` with me's and md's rule:
     - a path that is not UTF-8, or holds an ASCII control character or a backslash, gets the placeholder line
       `mk: replaced the --out file`;
     - a path that begins with `-` gets `./` in front;
     - a path made only of `A-Z a-z 0-9 _ . / , : @ + -` is printed as it is;
     - any other path is single-quoted, each `'` written `'\''`.

     Rows:
     - `mk: replaced r.txt` (R50, R51);
     - `mk: replaced 'a b.txt'` (R53);
     - `mk: replaced ./-r.txt` (R54);
     - `mk: replaced the --out file` (R55, a tab in the name);
     - `mk: replaced l.txt` for a symlink, named as given (R56).

     The path is one the holder typed, on a success line, which §6j J9 allows. mk's no-echo rule (MKE-W1..W4)
     covers errors only.
D12. Where it falls:
     - The line is printed right after the write succeeds, before the `--json` document goes to stdout, before the
       `card i of n` lines and before the watch-only note. So it is the first stderr line (R51, R57, R58).
     - No line is printed:
       - when the file did not exist (R52);
       - when the write fails (R61: exit 32, today's text);
       - for a standard-stream name (R62: `--out /dev/stdout`, a regular file through the link, gets no line).
D13. The mode and atomicity of the write do not change (`write_private`: 0600, temporary file then rename).

### J10 leading-dash remedy

D14. A tip goes into `clap_text::clap_error_text`, ported from ms's D11.
     - It applies to an `UnknownArgument` whose position N is found, where argv[N] begins with `-` and argv[N-1] is
       exactly the long name (`--x`, no `=`) of a value-taking option of the subcommand at argv[1]. mk declares no
       short options.
     - That error gets the tip right after its error sentence, before any `[possible values]` or suggestion tip:
       `\n\n  tip: a value that begins with '-' is read as a flag; write it as <flag>=VALUE or ./VALUE`.
     - `<flag>` is argv[N-1], a declared name, never argument text. `VALUE` is the literal word.
     - ` or ./VALUE` is printed only when that option's value is a path, meaning value name `FILE`, `DIR` or
       `OUT`:
       - `--in`, `--keys`, `--out` and `--from-md1-set` on `encode`;
       - `--in` on `decode`, `inspect`, `verify`, `address`, `derive` and `repair`;
       - `--out` on `vectors` (`<OUT>`, a directory) and `gen-man` (`<DIR>`).
     - Any other option's remedy ends `write it as <flag>=VALUE` (R73: `--index=VALUE`).
     - No tip:
       - for a positional (R74), because an mk positional is an mk1 string, not a path. This narrows §6j J10's
         positional clause for mk, as ms did (W8);
       - when argv[N-1] carries `=` (R75).

     Rows: R70 (the §6j test), R71 (the full text), R76, R77. The printed remedies work (R72, pin).

## 3. Changes

### 3.1 Code (`crates/mk-cli/src`, lines at bd8541e)

- New module, the builder names it (for example `stdio_contract.rs`). It holds:
  - the D1/D3 ordinals;
  - the D5 hint (`stdin_hint(what, flag)`, which prints only when stdin is a terminal);
  - the D6 BOM strip, a function returning a borrowed `&str`;
  - `shell_word(path) -> Option<String>` (D11);
  - `stdio_alias_of`, with its helpers `spelled_alias` and `alias_fd`. These are copied from
    `vendor/mnemonic-io-lib/src/write.rs:160-237` because they are private there. On a target that is not unix,
    the alias test is `None`.
- `cmd/mod.rs` `read_mk1_strings` (478):
  - the D1 refusal after the no-channel check (483-485);
  - the D5 hint before the stdin read (492/504);
  - the D6 strip of the stdin and the `--in` buffers before `push_stripped_lines`;
  - the "ignore additional `-`" branch (506-507) goes away.
- `keyfile.rs` `read_key_records` (143): the D5 hint before the stdin read (146), with `flag`.
- `cmd/encode.rs`:
  - `run` (128) starts with D7, then D8 (`--out -` -> `None`);
  - D3 goes immediately before line 220;
  - D11/D12's line goes after a successful `write_private` (537), before the JSON print (554);
  - `refuse_output_that_is_an_input` (623): D10 in the X1 comparison (664);
  - `read_md1_set` (795): the D5 hint before the stdin read (798).
- `clap_text.rs` `clap_error_text` (127): D14 in the `UnknownArgument` arm (204-209), using `argv_position`'s N.

### 3.2 Help text (`mk encode --help`; lines at bd8541e)

- `cmd/encode.rs:56`, old line ``    /// `--keys`, `--from-md1-set`). With --json, FILE gets the mk1 strings and the JSON goes to stdout. SPEC §6b.``
  -> new lines:
  ``    /// `--keys`, `--from-md1-set`); stdin read through `-` counts only when FILE names stdin's``
  ``    /// own stream (`/dev/stdin`, `/dev/fd/0`). Replacing an existing file prints``
  ``    /// `mk: replaced FILE` on stderr. `--out -` is stdout (with --json it is refused, exit 64);``
  ``    /// a file named `-` is `./-`. With --json, FILE gets the mk1 strings and the JSON goes to stdout. SPEC §6b.``

  Each new line keeps the old line's indent of 4 spaces before `///`. No test pins this help text:
  `grep -rln 'goes to stdout. SPEC' crates/mk-cli/tests` is empty. `mk gen-man` renders the same text; the repo
  commits no man page.

### 3.3 Spec delta (each old text matches once, counted with `grep -c -F` at bd8541e)

mk's specs hold no `--out` contract sentence. The `--out` contract lives in `--help` and the manual (§7). The one
stdin sentence is in `design/SPEC_mk_derive_address.md`:
- old "stdin `-` per existing convention) → `KeyCard`" -> new "stdin `-` per existing convention; a second `-` is
  refused before any read, exit 64, §6j J2) → `KeyCard`".

### 3.4 CHANGELOG (`crates/mk-cli/CHANGELOG.md`, `## [Unreleased]`, `### Fixed`, a new first item)

"- **stdin and `--out` follow the constellation script contract** (§6j J2, J3, J4, J6, J8, J10). Two `-` in one
command (`mk decode - -`, `mk encode --keys - --from-md1-set -`) are refused, exit 64, where stdin was read once or
the run failed at 2. A read from stdin at a terminal first prints one line naming what it reads, for example `mk:
reading the mk1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)`; what is typed
stays visible. One leading UTF-8 byte-order mark is removed from an mk1 file or stdin (it failed at 2). `mk encode
--out -` is stdout (it wrote a file named `-`), and `--json --out -` is refused, exit 64. Replacing an existing
`--out` file prints `mk: replaced <FILE>` on stderr. `mk encode --keys - --out F < F` now replaces F (it was
refused, exit 8): stdin is never the same file as an `--out` path. A value that begins with `-` after an option
gets a tip: `write it as <flag>=VALUE or ./VALUE`."

## 4. Holder-visible changes

| case | today (bd8541e) | after |
|---|---|---|
| two `-` on an mk1 reader (`- -`, `--in - -`) | exit 0, stdin read once (R1-R4, R6, R7); exit 2 (R5, R8) | exit 64, `<J2p>` (D1) |
| two `-` on `mk encode` | exit 2, `--from-md1-set stdin: no md1 strings found …` | exit 64, `<J2>` (D3) |
| stdin at a terminal | silent wait | one stderr line `mk: reading <what> from stdin — end with Ctrl-D. (Or give it with <flag> FILE.)` (D5) |
| one leading BOM in an mk1 file or on stdin | exit 2, `invalid HRP` | read as without it (D6) |
| `mk encode --out -` | exit 0, a 0600 file `./-`, stdout empty | stdout, no file (D8) |
| `mk encode --json --out -` | exit 0, JSON on stdout and a file `./-` | exit 64, envelope `--out - and --json both write to stdout; give --out FILE, or leave out --out.` (D7) |
| `--out` replaces an existing file | silent | stderr `mk: replaced <path>` (§6h quoted) or `mk: replaced the --out file`, first (D11, D12) |
| `encode --keys - --out F < F` (also `--in -`, `--from-md1-set -`) | exit 8, `… the same file as standard input (…)` | exit 0, F replaced, `mk: replaced F` (D10) |
| leading-dash value after a value option | exit 64, no remedy | exit 64, `  tip: a value that begins with '-' is read as a flag; write it as <flag>=VALUE[ or ./VALUE]` (D14) |
| `mk encode --out` help | as at bd8541e | §3.2 |

Exit codes:
- 64 is new for D1, D3 and D7.
- 0 to 64 for the D1 commands that exit 0 today.
- 2 to 64 for R5, R8, R9-R11, R17 and R18.
- 8 to 64 for R15.
- 8 to 0 for D10's commands.
- 2 to 0 for D6's inputs.

No other exit code changes.

## 5. RED rows

Each row runs under `bash -c` in a fresh empty directory, with stdin `/dev/null` and the base binary first on
PATH. The base binary is `cargo build --locked -p mk-cli` at bd8541e (`mk 0.20.0-dev`).
- Runner: `ROWTMP=/scratch/cache/tmp/<your dir>/rows bash design/FIX_stdio_contract.run-rows.sh
  design/FIX_stdio_contract.rows.tsv "$PWD/target/debug" <OUT>`. This is md#99's runner with the tool name in its
  comment changed.
- Rows: `design/FIX_stdio_contract.rows.tsv`, committed here, one row per line as id TAB command.
- R0 prints which binary ran.
- An `O` row is the oracle: today's output that its R row must equal after the fix (stdout, stderr and exit, byte
  for byte).
- A pin passes today and must still pass.
- The pty rows (R20-R24, R26-R28) make their own terminal with util-linux `script(1)` under `timeout`.

Fixtures are public test data:
- `C1`, `C2` are the two mk1 strings of `mk encode --xpub <TV1 master xpub> --origin-fingerprint 3442193e
  --origin-path m --policy-id-stub 00000000`. TV1 is BIP-32 test vector 1, and `card.txt` holds `C1` and `C2`.
- `k.txt` holds one key record, TV1's m/0H as `[3442193e/0h]xpub68Gmy…`. `k2.txt` adds TV1's m/0H/1.
- `m.txt` holds `md1yqpqqxqq8xtwhw4xwn4qh`, the output of `md encode 'wpkh(@0/<0;1>/*)'`.
- `<J2>` and `<J2p>` are §2's texts.

| row | what | today (appendix) | GREEN |
|---|---|---|---|
| R1 | `mk decode - - < card.txt` (§6j J2 test) | exit 0, the decode | exit 64, stdout empty, stderr `<J2p>` with `the first positional` / `the second positional` |
| R2 | `mk decode --in - - < card.txt` | exit 0, the decode | exit 64, stderr `<J2p>` with `--in` / `the first positional` |
| R3 | `mk inspect - -` | exit 0 | as R1 |
| R4 | `mk verify - -` | exit 0, `OK: …` | as R1 |
| R5 | `mk address - -` | exit 2, `--address-type required …` | as R1 |
| R6 | `mk derive --index 0 - -` | exit 0 | as R1 |
| R7 | `mk repair - -` | exit 0, the strings, two notes | exit 64, stdout empty, stderr `<J2p>` (R1's places) then `note: `mk repair` is deprecated …` |
| R8 | `mk decode "$C1" - -` | exit 2, `chunked-header malformed: received 3 chunks …` | exit 64, `<J2p>` with `the second positional` / `the third positional` |
| R9 | `mk encode --keys - --from-md1-set - < k.txt` | exit 2, `--from-md1-set stdin: no md1 strings found …` | exit 64, stdout empty, stderr `error: --keys and --from-md1-set both read stdin, and stdin can be read once. Give `-` to one of them and a file to the other.` |
| R10 | `mk encode --in - --from-md1-set - < k.txt` | as R9 | as R9 with `--in and --from-md1-set` |
| R11 | `mk encode --keys k.txt --from-md1-set - --from-md1-set - < m.txt` | as R9 | `<J2>` with `the first --from-md1-set and the second --from-md1-set` |
| R12 | `mk decode - < card.txt`, the `<J2p>` remedy (pin) | exit 0, `remedy exit 0` | unchanged |
| R13 | `mk encode --keys k.txt --from-md1-set - < m.txt`, the `<J2>` remedy (pin) | exit 0, `remedy exit 0` | unchanged |
| R14 | `mk encode --in - --keys - …` (pin, D3 order) | exit 64, `--in and --keys are mutually exclusive …` | unchanged |
| R15 | `mk encode --keys - --from-md1-set - --out k.txt < k.txt` | exit 8, X1 text, stdout `1` | exit 64, R9's text, stdout `1` (`k.txt` untouched) |
| R16 | `mk decode --in - "$C1" - < card.txt` | exit 2, `chunked-header malformed …` | exit 64, `<J2p>` with `--in` / `the second positional` |
| R17 | `mk encode --keys - --from-md1-set m.txt --from-md1-set - < k.txt` | as R9 | `<J2>` with `--keys and the second --from-md1-set` |
| R18 | `mk encode --keys k.txt --from-md1-set m.txt --from-md1-set - --from-md1-set - < m.txt` | as R9 | `<J2>` with `the second --from-md1-set and the third --from-md1-set` |
| R19 | `mk decode --json - - < card.txt` | exit 0, the JSON | exit 64, stdout `{"error":{"details":null,"exit_code":64,"kind":"UsageError","message":"the first positional and the second positional both read stdin, and stdin can be read once. Give `-` once."},"schema_version":1}`, stderr empty |
| R20 | §6j J3 test form, `mk encode --keys -` at a pty | 0 | 1 |
| R21 | `mk decode -` at a pty, exact line | 0 | 1 (`mk: reading the mk1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)`) |
| R22 | `mk verify --in -` at a pty | 0 | 1 (R21's line) |
| R23 | `mk encode --in -` at a pty | 0 | 1 (`… the key records, one per line, … --in FILE.)`) |
| R24 | `mk encode --keys k.txt --from-md1-set -` at a pty | 0 | 1 (`… the md1 strings, one per line, … --from-md1-set FILE.)`) |
| R25 | `mk decode - < /dev/null`, grep `from stdin` (pin) | 0 | 0 |
| R26 | a typed mk1 at a pty is shown (pin, ruling 3) | 1 | 1 |
| R27 | `mk decode - -` at a pty | 0 | 1 (the `<J2p>` line only; no hint) |
| R28 | `mk derive --index 0 -` at a pty | 0 | 1 (R21's line) |
| R30 | BOM + card on stdin, `mk decode -` | exit 2, `invalid HRP` | = O30 |
| R31 | BOM + card + CRLF in `--in b.txt` | exit 2 | = O31 |
| R32 | BOM + card on `mk verify --in -` | exit 2 | = O32 |
| R33 | two BOMs (pin) | exit 2, `invalid HRP` | unchanged |
| R34 | BOM in argv (pin) | exit 2, `invalid HRP` | unchanged |
| R35 | BOM + key record on `--keys -` = without (pin) | `same` | unchanged |
| R36 | BOM + md1 on `--from-md1-set -` = without (pin) | `same` | unchanged |
| R37 | CRLF and blank lines (pin) | exit 0 | unchanged |
| R40 | `mk encode --keys k.txt … --out -` | exit 0, `a file ./- exists` | = O40 |
| R41 | `… --json --out -` | exit 0, JSON and `a file ./- exists` | exit 64, stdout `{"error":{"details":null,"exit_code":64,"kind":"UsageError","message":"--out - and --json both write to stdout; give --out FILE, or leave out --out."},"schema_version":1}` then the blank line from `echo`, no file, stderr empty |
| R42 | `mk encode --keys - … --out - < k.txt` | exit 0, `a file ./- exists` | = O42 |
| R43 | `--out ./-` (pin) | exit 0, `a file ./- exists` | unchanged |
| R44 | `mk vectors --out -` (pin) | exit 0, `a directory ./- exists` | unchanged |
| R45 | `mk gen-man --out -` (pin) | exit 0, `a directory ./- exists` | unchanged |
| R50 | §6j J8 test form, `grep -c '^mk: replaced r.txt$'` | 0 | 1 |
| R51 | `--out r.txt` over `old`, then `cat r.txt` | exit 0, stdout C1′ C2′, stderr the note only | exit 0, stdout unchanged, stderr `mk: replaced r.txt` then `note: stdout is watch-only — public keys only, cannot spend` |
| R52 | new file, `grep -c replaced` (pin) | 0 | 0 |
| R53 | `--out 'a b.txt'`, first stderr line | the note | `mk: replaced 'a b.txt'` |
| R54 | `--out=-r.txt`, first stderr line | the note | `mk: replaced ./-r.txt` |
| R55 | a tab in the name, first stderr line | the note | `mk: replaced the --out file` |
| R56 | `--out l.txt`, `l.txt` a symlink | the note, `l.txt is still a link` | `mk: replaced l.txt`, `l.txt is still a link` |
| R57 | two-card batch `--out r.txt` over `old` | stderr `card 1 of 2: lines 1-2`, `card 2 of 2: lines 3-4`, the note | stderr `mk: replaced r.txt` then those three lines |
| R58 | `--json --out r.txt` over `old` | exit 0, the JSON, stderr the note | stdout unchanged, stderr `mk: replaced r.txt` then the note |
| R59 | `--keys k.txt --out k.txt` (pin) | exit 8, `… same file as the --keys file …` | unchanged |
| R60 | `mk encode --keys - --out k.txt < k.txt` | exit 8, `… same file as standard input (--keys -) …`, `k.txt` the record | exit 0, stdout C1′ C2′ (`k.txt` now holds the card), stderr `mk: replaced k.txt` then the note |
| R61 | `--out d`, a directory (pin) | exit 32, `mk: cannot write the output: the --out file: Is a directory (os error 21)` | unchanged (no replace line) |
| R62 | `--out /dev/stdout` (pin) | exit 0, the strings and the note | unchanged (no replace line) |
| R63 | `--keys - --out /dev/stdin < k.txt` (pin, D10) | exit 8, `… same file as standard input (--keys -) …` | unchanged |
| R64 | `--keys /dev/stdin --out k.txt < k.txt` (pin, D10, W7) | exit 8, `… same file as the --keys file …`, `1` | unchanged |
| R65 | an existing regular file under `/dev/shm`, `grep -c '^mk: replaced '` | 0 | 1 |
| R66 | `--keys - < k.txt >> k.txt` (pin, X2) | exit 8, X2 text, `1` | unchanged |
| R67 | `--from-md1-set - --out m.txt < m.txt`, `head -c 4 m.txt` | exit 8, `… standard input (--from-md1-set -) …`, `md1y` | exit 0, stdout `mk1q`, stderr `mk: replaced m.txt` then the note |
| R70 | §6j J10 test, `grep -c -- '--keys=VALUE or ./VALUE'` | 0 | 1 |
| R71 | `mk decode --in -lead.txt` | exit 64, error, usage, footer | exit 64, stderr `error: unexpected argument at position 3 (not echoed)`, blank, `  tip: a value that begins with '-' is read as a flag; write it as --in=VALUE or ./VALUE`, blank, `Usage: mk decode [OPTIONS] [MK1_STRINGS]...`, blank, `For more information, try '--help'.` |
| R72 | the two remedies `--in=-lead.txt` and `--in ./-lead.txt` run (pin) | exit 0, two `xpub:` lines | unchanged |
| R73 | `mk derive --in card.txt --index -1` | exit 64, position 5 | as R71's shape with position 5, `write it as --index=VALUE` (no `./VALUE`), the derive usage |
| R74 | `mk decode -lead`, a positional (pin) | exit 64, position 2, no tip | unchanged |
| R75 | `mk decode --in=card.txt -z` (pin) | exit 64, position 3, no tip | unchanged |
| R76 | `mk encode … --out -o.txt` | exit 64, position 7 | as R71's shape with position 7, `--out=VALUE or ./VALUE`, `Usage: mk encode [OPTIONS]` |
| R77 | `mk vectors --out -v` | exit 64, position 3 | as R71's shape with position 3, `--out=VALUE or ./VALUE`, `Usage: mk vectors [OPTIONS]` |

C1′ and C2′ are the two strings of the `k.txt` card (O40's stdout).

Counts, all run on the base binary (appendix): 74 rows, made up of R0, 45 RED rows, 23 pins and 5 oracles.
- RED: R1-R11, R15-R24, R27, R28, R30-R32, R40-R42, R50, R51, R53-R58, R60, R65, R67, R70, R71, R73, R76, R77.
- Pins: R12-R14, R25, R26, R33-R37, R43-R45, R52, R59, R61-R64, R66, R72, R74, R75.
- Oracles: O30, O31, O32, O40, O42.

## 6. Tests

A new file, `crates/mk-cli/tests/stdio_contract.rs`, has one test per R row, named exactly `stdio_r<N>_<what>`:
- J2:
  - `stdio_r1_decode_dash_dash_refused`, `stdio_r2_in_dash_and_dash_refused`, `stdio_r3_inspect_dash_dash_refused`,
    `stdio_r4_verify_dash_dash_refused`, `stdio_r5_address_dash_dash_refused`,
    `stdio_r6_derive_dash_dash_refused`, `stdio_r7_repair_dash_dash_refused`,
    `stdio_r8_dash_places_counted_among_positionals`;
  - `stdio_r9_encode_keys_and_md1_set_dash_refused`, `stdio_r10_encode_in_and_md1_set_dash_refused`,
    `stdio_r11_two_md1_set_dashes_refused`;
  - `stdio_r12_remedy_single_dash_reads_stdin`, `stdio_r13_remedy_file_and_dash_reads_stdin`,
    `stdio_r14_mutual_exclusion_before_j2`, `stdio_r15_j2_before_same_file_guard`,
    `stdio_r16_in_dash_and_second_positional`, `stdio_r17_keys_and_second_md1_set`,
    `stdio_r18_md1_set_ordinals`, `stdio_r19_dash_dash_json_envelope`.
- J3: `stdio_r20_tty_hint_spec_row`, `stdio_r21_tty_hint_decode`, `stdio_r22_tty_hint_verify_in_dash`,
  `stdio_r23_tty_hint_encode_in_dash`, `stdio_r24_tty_hint_md1_set`, `stdio_r25_no_hint_off_a_terminal`,
  `stdio_r26_typed_card_is_shown`, `stdio_r27_dash_dash_refused_before_hint`, `stdio_r28_tty_hint_derive`.
- J4: `stdio_r30_bom_decode_stdin`, `stdio_r31_bom_decode_in_file_crlf`, `stdio_r32_bom_verify_in_dash`,
  `stdio_r33_second_bom_kept`, `stdio_r34_bom_in_argv_not_removed`, `stdio_r35_bom_keys_stdin_unchanged`,
  `stdio_r36_bom_md1_set_stdin_unchanged`, `stdio_r37_crlf_blank_lines_unchanged`.
- J6: `stdio_r40_out_dash_is_stdout`, `stdio_r41_out_dash_with_json_refused`,
  `stdio_r42_out_dash_with_keys_dash`, `stdio_r43_dot_slash_dash_is_a_file`,
  `stdio_r44_vectors_out_dash_is_a_directory`, `stdio_r45_gen_man_out_dash_is_a_directory`.
- J8:
  - `stdio_r50_replaced_line_spec_row`, `stdio_r51_replaced_line_encode`, `stdio_r52_no_replaced_line_for_a_new_file`;
  - `stdio_r53_replaced_path_single_quoted`, `stdio_r54_replaced_leading_dash_gets_dot_slash`,
    `stdio_r55_replaced_unprintable_path_named_by_flag`, `stdio_r56_replaced_symlink_named_as_given`;
  - `stdio_r57_replaced_line_before_card_lines`, `stdio_r58_replaced_line_with_json`;
  - `stdio_r59_in_equals_out_still_refused`, `stdio_r60_stdin_is_never_the_same_file`,
    `stdio_r61_no_replaced_line_on_a_failed_write`, `stdio_r62_no_replaced_line_for_a_stream_name`;
  - `stdio_r63_stream_alias_of_stdin_still_refused`, `stdio_r64_keys_dev_stdin_same_file_still_refused`,
    `stdio_r65_replaced_line_for_a_regular_file_under_dev_shm`, `stdio_r66_stdout_same_as_stdin_still_refused`,
    `stdio_r67_md1_set_stdin_is_never_the_same_file`.
- J10: `stdio_r70_leading_dash_tip_spec_row`, `stdio_r71_leading_dash_tip_full_text`,
  `stdio_r72_leading_dash_remedies_run`, `stdio_r73_leading_dash_tip_non_path_option`,
  `stdio_r74_no_tip_for_a_positional`, `stdio_r75_no_tip_after_an_equals_flag`,
  `stdio_r76_leading_dash_tip_encode_out`, `stdio_r77_leading_dash_tip_vectors_out`.

How each test runs:
- It runs its row's command as printed in the rows file, through `bash -c` in a fresh temporary directory, with
  `env!("CARGO_BIN_EXE_mk")`'s directory first on PATH. It asserts the GREEN column.
- An R test with an O row runs the O form in the same test and asserts equal stdout, stderr and exit.

Platform gates:
- The pty rows (R20-R24, R26-R28) are `#[cfg(target_os = "linux")]` (util-linux `script -qfec`). They fail, not
  skip, when `script` is missing.
- These rows are `#[cfg(unix)]`, per brief ruling 6:
  - R54, R72, R74, R75 and R76: files whose names begin with `-`;
  - R55: a tab in a file name;
  - R56: a symlink;
  - R62, R63 and R64: `/dev/stdout` and `/dev/stdin`;
  - R40, R42, R43, R44 and R45: files named `-`.
- R65 (`/dev/shm`) is `#[cfg(target_os = "linux")]`.

Unit tests:
- `bom_removed_once`: `"\u{feff}x"` -> `"x"`, `"\u{feff}\u{feff}x"` -> `"\u{feff}x"`, `"x"` -> `"x"`.
- `shell_word_quotes_and_prefixes`: `r.txt`, `-r.txt` -> `./-r.txt`, `a b.txt` -> `'a b.txt'`, `it's` ->
  `'it'\''s'`.
- `shell_word_placeholder_for_unprintable_paths`: a tab, a newline, ESC, DEL and a backslash each give `None`.
- `stdin_ordinals`: 1 -> `first`, 10 -> `tenth`, 11 -> `11th`, 12 -> `12th`, 13 -> `13th`, 21 -> `21st`, 22 ->
  `22nd`, 23 -> `23rd`, 101 -> `101st`, 111 -> `111th`.
- `stdio_alias_matches_io_lib` (unix): `/dev/stdin`, `/dev/fd/0`, `/proc/self/fd/1` and `/dev/stdout` are aliases,
  while `/dev/shm/x` and `r.txt` are not.
- `clap_text::tests::leading_dash_path_options`: it walks `Cli::command()` and asserts that the set of (subcommand,
  `--flag`) pairs that get ` or ./VALUE` is exactly D14's twelve pairs (`encode --from-md1-set`, `encode --in`,
  `encode --keys`, `encode --out`, `--in` on `decode inspect verify address derive repair`, `vectors --out`,
  `gen-man --out`).

The first five unit tests live in the new module's `tests`.

Tests that change. These were found by grep of `crates/mk-cli/tests` for two `-`, for `--keys -`/`--in -`/
`--from-md1-set -` with `--out` on the input's file, for `--out` over an existing file with a stderr assert, for
`OVERWRITES`/`SPEC §6b` help pins, for BOM rows on the mk1 readers and for unknown-argument goldens:
- `in_dash_stdin.rs:111` `in_dash_r7_in_dash_and_dash_read_once`. Today it is `pair(&["decode", "--in", "-", "-"],
  &["decode", "-"], 0)`, which reads stdin once. It becomes: exit 64, stdout empty, stderr `error: --in and the
  first positional both read stdin, and stdin can be read once. Give `-` once.` followed by a newline. This closes
  `[mk-in-dash-r7-read-once-untested]`: the read-once branch it guarded is deleted (§8).
- `bh1119_mk_out_writes.rs:345` `i6_out_same_file_as_stdin_refuses` (`encode --in - --policy-id-stub deadbeef --out
  keys < keys`). Today it asserts exit 8 and `x1("keys", "standard input (--in -)")`. It becomes: exit 0,
  `e.text("keys")` equals the stdout of the same command with `--out` dropped and stdin from a copy of `KEYS`,
  and stderr `mk: replaced keys\n` then the watch-only note (D10). Its name changes to
  `i6_out_same_file_as_stdin_replaces`.

These stay:
- `bh1119_mk_out_writes.rs:419` and `in_dash_stdin.rs:195` (X2, R66);
- the exit-8 path rows of `bh1119_mk_out_writes.rs` (path inputs);
- `control_out_overwrites_and_tightens` and `control_out_symlink_replaces_its_target`, which assert exit, contents,
  mode and link, not stderr;
- `channels.rs` `out_overwrites_and_truncates`, which asserts stderr only in a failure message, and
  `out_does_not_suppress_the_card` (a new file);
- `bh1119_line_readers.rs` (encode readers only);
- `no_argv_echo.rs:250-263`, where argv[N-1] is not a value option (`dd`, `11223344`).

The builder runs the full suite on GREEN. Its report lists any other test whose pinned stderr gains a D5, D11 or
D14 line, with the diff of its expectation. None is known.

## 7. Manual lockstep

This goes in a separate mnemonic-toolkit PR, in `docs/manual/src/40-cli-reference/44-mk-cli.md`. Lines are at tk
`a399b9f5`, and each old text matches once (`grep -c -F` = 1, run at `a399b9f5`). Line 42 also corrects a stale exit
code: the same-file refusal is exit 8 (R59), not 64.
- line 42, old "FILE may not be one of the inputs (`--in`, `--keys`, `--from-md1-set`, or standard input): that is
  refused (exit `64`) before anything is read or written |" -> new "Replacing an existing file prints `mk: replaced
  <FILE>` on stderr. `--out -` is stdout (with `--json` it is refused, exit `64`); a file named `-` is `./-`. FILE
  may not be one of the inputs (`--in`, `--keys`, `--from-md1-set`): that is refused (exit `8`) before anything is
  read or written; stdin read through `-` counts only when FILE names stdin's own stream (`/dev/stdin`,
  `/dev/fd/0`) |"
- line 409, old "the corrupted strings are large or already in a file." -> new "the corrupted strings are large or
  already in a file. `-` reads stdin once per command: a second `-` (`mk decode - -`, `mk decode --in - -`, `mk
  encode --keys - --from-md1-set -`) is refused before anything is read, exit 64 (`error: the first positional and
  the second positional both read stdin, and stdin can be read once. Give `-` once.`; on `mk encode` the text ends
  `Give `-` to one of them and a file to the other.`). At a terminal mk first prints one line on stderr naming what
  it reads, for example `mk: reading the mk1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with
  --in FILE.)`; what you type is shown. One leading byte-order mark (U+FEFF) is removed from stdin or an `--in`
  file; CRLF line ends and blank lines are accepted."
- line 664, old "no input named at all: no positional, no `--in`, no `-`); nothing ran. |" -> new "no input named at
  all: no positional, no `--in`, no `-`; two `-` in one command; `mk encode --json --out -`); nothing ran. A value
  that begins with `-` after an option gets the tip `write it as <flag>=VALUE or ./VALUE` (`./VALUE` for a path). |"
- line 671, old "`mk encode` refuses (exit 8, before reading anything) an `--out` FILE or a redirected stdout that is
  the same file as one of its inputs, naming both." -> new "`mk encode` refuses (exit 8, before reading anything) an
  `--out` FILE or a redirected stdout that is the same file as one of its inputs, naming both; stdin read through
  `-` is never the same file as an `--out` path, so `mk encode --keys - --out F < F` replaces F, while an `--out`
  that names stdin's own stream (`/dev/stdin`, `/dev/fd/0`) is still refused. Replacing an existing file prints
  `mk: replaced <FILE>` on stderr, the path as given and quoted for the shell (`mk: replaced the --out file` when it
  cannot be printed)."

## 8. Records

WORDING_REVIEW, to log (all mk):
- W1: the J2 texts with mk's places, and mk's `error: ` prefix in place of §6j's `<tool>: ` on the J2 and J6
  refusals.
  - The `<J2p>` form (`Give `-` once.`) is used for every pair holding an mk1 positional, including `--in` plus a
    positional (D1, review-fixdoc-md-stdio-1209 I-1 followability).
  - The positional ordinals follow md (to `tenth`, then `11th` …).
  - The `--from-md1-set` ordinals (`the second --from-md1-set`, D3) are counted among all `--from-md1-set` values
    and used only when two or more are given.
- W2: the D5 `<what>` words (`the mk1 strings, one per line,`, `the key records, one per line,`, `the md1 strings,
  one per line,`) and their flags.
- W3: D7's text (§6j J6), as a usage error.
- W4: D11's `mk: replaced <path>` and its placeholder `mk: replaced the --out file`.
- W5: D12's placement, first on stderr, before the `--json` document and the `card i of n` lines.
- W6: D3's order: the J2 check before the same-file guard (mk's usage-before-refusal order; md chose the guard
  first, its D4).
- W7: D10's narrowing: `--keys /dev/stdin --out F < F` keeps exit 8, while `--keys -` replaces F (R64).
- W8: D14's tip text, the path set `FILE`/`DIR`/`OUT`, and the narrowing that gives no tip for a positional (as
  ms).
- W9: the §3.2 help sentences.
- W10: the §7 manual texts and the exit 64 -> 8 correction on line 42.
- W11: the §3.4 CHANGELOG item.

FOLLOWUPS lines, listed for direct push to mk `design/FOLLOWUPS.md` after merge (none in this PR):
- `- [mk-decode-dash-dash-read-once] status=closed@<GREEN sha> grade=M kind=input owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=mk-md-decode-dash-twice-silent repo=mk :: mk decode/inspect/verify/address/derive/repair - - (and --in - -) read stdin once, and mk encode --keys - --from-md1-set - failed at 2; refused at 64 with the §6j J2 text (2026-12-10: fixed).`
- `- [mk-silent-tty-wait] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=constellation-silent-tty-waits repo=mk :: every mk stdin read at a terminal prints the §6j J3 line; the constellation item stays open for the other tools (2026-12-10: fixed).`
- `- [mk-decode-bom-refused] status=closed@<GREEN sha> grade=M kind=input owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md repo=mk :: one leading UTF-8 BOM is removed from mk1 strings read from stdin or an --in file (§6j J4) (2026-12-10: fixed).`
- `- [mk-out-dash-is-file] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=constellation-out-dash-is-file repo=mk :: mk encode --out - is stdout and --json --out - is refused at 64 (§6j J6); the constellation item stays open for the other tools (2026-12-10: fixed).`
- `- [mk-out-replace-notice] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=constellation-out-replace-notice-unbuilt repo=mk :: mk encode prints mk: replaced <path> when --out replaces a file, and stdin through - is never the same file as --out (§6j J8) (2026-12-10: fixed).`
- `- [mk-leading-dash-no-remedy] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=ms-mk-leading-dash-no-remedy repo=mk :: a leading-dash value after an mk value option gets the §6j J10 tip; no tip for a positional (logged narrowing) (2026-12-10: fixed).`
- `- [mk-manual-same-file-exit-64] status=open grade=M kind=docs owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md#7 repo=mnemonic-toolkit :: 44-mk-cli.md line 42 says the --out same-file refusal is exit 64; mk exits 8 (R59); the §7 lockstep text fixes it in the tk PR.`
- An edit of an existing line, not a new line: `[mk-in-dash-r7-read-once-untested]` becomes `status=closed@<GREEN
  sha>` with ` (2026-12-10: the read-once branch is deleted; in_dash_r7 now asserts the J2 refusal.)` appended.

SECRET lines:
SECRET none. There is no change to secret handling:
- mk reads no seed or passphrase.
- D5 prints a fixed line and leaves the terminal as it is, per the 2026-12-09 ruling.
- D6 removes one fixed character by borrowing a slice of the read buffer, so no second copy of the text is made.
- D11 prints a path the holder typed, on a success line only, as §6j J9 allows.
- D14 prints only a declared flag name.

## 9. Gate

The repo's full gate on the GREEN head is coordinator `scripts/build-gate.sh` for `[mnemonic-key]`. It runs:
- `cargo +1.95.0 fmt --check --all`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo nextest run --workspace --no-fail-fast`;
- the extras: build, gen-vectors-nextest, gen-vectors-clippy, doc-tests, docs-only-test, shared-ci,
  vector-checksum, vectors-roundtrip, freebsd, fuzz-build, vendor-shared, vendor and vendor-test.

A `gate-receipt.sh check` exit 0 on that head also counts.

Then the 74 rows are re-run on the GREEN binary with `ROWTMP=/scratch/cache/tmp/<your dir>/rows bash
design/FIX_stdio_contract.run-rows.sh design/FIX_stdio_contract.rows.tsv "$PWD/target/debug" <OUT>`. Each R row
must match its GREEN column; an R row with an O row must equal it byte for byte; pins stay unchanged.

## Appendix: RED run at bd8541e (verbatim runner output; each stream capped at 12 lines)

### R0
$ command -v mk; mk --version
exit=0
--- stdout
/scratch/cache/fix-stdio-mk-1210/bin/mk
mk 0.20.0-dev
--- stderr
### R1
$ printf '%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > card.txt; mk decode - - < card.txt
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
$ printf '%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > card.txt; mk decode --in - - < card.txt
exit=0
--- stdout
xpub:                xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8
origin_fingerprint:  3442193e
origin_path:         
policy_id_stubs:     00000000
chunks:              2 (long)
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R3
$ printf '%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > card.txt; mk inspect - - < card.txt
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
### R4
$ printf '%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > card.txt; mk verify - - < card.txt
exit=0
--- stdout
OK: mk1 string(s) decode cleanly (and any --xpub / --origin-* / --policy-id-stub / --from-md1 inputs match)
--- stderr
### R5
$ printf '%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > card.txt; mk address - - < card.txt
exit=2
--- stdout
--- stderr
error: --address-type required: cannot infer an address type from card origin  (only canonical single-sig account paths m/{44,49,84,86}'/<coin>'/<account>' auto-infer)
### R6
$ printf '%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > card.txt; mk derive --index 0 - - < card.txt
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
### R7
$ printf '%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > card.txt; mk repair - - < card.txt
exit=0
--- stdout
mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm
mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx
--- stderr
note: stdout is watch-only — public keys only, cannot spend
note: `mk repair` is deprecated and will be removed in a later release; use `mnemonic repair`, which takes the same mk1 strings and exits the same way.
### R8
$ printf '%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > card.txt; mk decode "$(head -1 card.txt)" - - < card.txt
exit=2
--- stdout
--- stderr
error: chunked-header malformed: received 3 chunks, header declares total_chunks = 2
### R9
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys - --from-md1-set - < k.txt
exit=2
--- stdout
--- stderr
error: --from-md1-set stdin: no md1 strings found (every line that does not start with `md1` is skipped, so check the path and that the file holds `md encode` output)
### R10
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --in - --from-md1-set - < k.txt
exit=2
--- stdout
--- stderr
error: --from-md1-set stdin: no md1 strings found (every line that does not start with `md1` is skipped, so check the path and that the file holds `md encode` output)
### R11
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > m.txt; mk encode --keys k.txt --from-md1-set - --from-md1-set - < m.txt
exit=2
--- stdout
--- stderr
error: --from-md1-set stdin: no md1 strings found (every line that does not start with `md1` is skipped, so check the path and that the file holds `md encode` output)
### R12
$ printf '%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > card.txt; mk decode - < card.txt; echo "remedy exit $?"
exit=0
--- stdout
xpub:                xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8
origin_fingerprint:  3442193e
origin_path:         
policy_id_stubs:     00000000
chunks:              2 (long)
remedy exit 0
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R13
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > m.txt; mk encode --keys k.txt --from-md1-set - < m.txt; echo "remedy exit $?"
exit=0
--- stdout
mk1qpaa85pqqsq52a6af56yyxf7lcqcpqyqsqyqfz9jrc6yyxf7gl76e0g0zztsgwmccc7zps6w7nke5yganqqy0tgk9qk85w2y4z95r8hrswjl
mk1qpaa85ppuc3kzsgrtfuyvc4y5g9xt0m24wdwnznvq69gr3fwfvpjcra4gqx8qm8ue3tw7n6teqg49pap5wty3n2
remedy exit 0
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R14
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --in - --keys - --policy-id-stub 00000000 < k.txt
exit=64
--- stdout
--- stderr
error: --in and --keys are mutually exclusive; both name the key-record file, so supplying two would leave it ambiguous which one minted the cards. Use --in.
### R15
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys - --from-md1-set - --out k.txt < k.txt; r=$?; wc -l < k.txt; exit $r
exit=8
--- stdout
1
--- stderr
error: the --out file is the same file as standard input (--keys -), so writing the card would replace the input mk is reading. Write to a new name.
### R16
$ printf '%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > card.txt; mk decode --in - "$(head -1 card.txt)" - < card.txt
exit=2
--- stdout
--- stderr
error: chunked-header malformed: received 3 chunks, header declares total_chunks = 2
### R17
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > m.txt; mk encode --keys - --from-md1-set m.txt --from-md1-set - < k.txt
exit=2
--- stdout
--- stderr
error: --from-md1-set stdin: no md1 strings found (every line that does not start with `md1` is skipped, so check the path and that the file holds `md encode` output)
### R18
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > m.txt; mk encode --keys k.txt --from-md1-set m.txt --from-md1-set - --from-md1-set - < m.txt
exit=2
--- stdout
--- stderr
error: --from-md1-set stdin: no md1 strings found (every line that does not start with `md1` is skipped, so check the path and that the file holds `md encode` output)
### R19
$ printf '%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > card.txt; mk decode --json - - < card.txt
exit=0
--- stdout
{"chunks":2,"code_variant":"long","origin_fingerprint":"3442193e","origin_path":"","policy_id_stubs":["00000000"],"schema_version":1,"xpub":"xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8"}
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R20
$ sleep 4 | timeout 2 script -qfec 'mk encode --keys - --policy-id-stub 00000000' /dev/null | grep -c '(Or give it with --keys FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R21
$ sleep 4 | timeout 2 script -qfec 'mk decode -' /dev/null | grep -c -F 'mk: reading the mk1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R22
$ sleep 4 | timeout 2 script -qfec 'mk verify --in -' /dev/null | grep -c -F 'mk: reading the mk1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R23
$ sleep 4 | timeout 2 script -qfec 'mk encode --in - --policy-id-stub 00000000' /dev/null | grep -c -F 'mk: reading the key records, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R24
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; sleep 4 | timeout 2 script -qfec 'mk encode --keys k.txt --from-md1-set -' /dev/null | grep -c -F 'mk: reading the md1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --from-md1-set FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R25
$ mk decode - < /dev/null 2>&1 | grep -c 'from stdin'
exit=1
--- stdout
0
--- stderr
### R26
$ (sleep 1; printf 'mk1zzshownzz\n'; sleep 3) | timeout 3 script -qfec 'mk decode -' /dev/null 2>/dev/null | grep -c mk1zzshownzz
exit=0
--- stdout
1
--- stderr
### R27
$ sleep 4 | timeout 2 script -qfec 'mk decode - -' /dev/null | grep -c -e 'both read stdin' -e 'from stdin —'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R28
$ sleep 4 | timeout 2 script -qfec 'mk derive --index 0 -' /dev/null | grep -c -F 'mk: reading the mk1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R30
$ printf '\xef\xbb\xbf%s\n%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx | mk decode -
exit=2
--- stdout
--- stderr
error: invalid HRP (not echoed); an mk1 string starts with mk1
### O30
$ printf '%s\n%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx | mk decode -
exit=0
--- stdout
xpub:                xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8
origin_fingerprint:  3442193e
origin_path:         
policy_id_stubs:     00000000
chunks:              2 (long)
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R31
$ printf '\xef\xbb\xbf%s\r\n%s\r\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > b.txt; mk decode --in b.txt
exit=2
--- stdout
--- stderr
error: invalid HRP (not echoed); an mk1 string starts with mk1
### O31
$ printf '%s\r\n%s\r\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > b.txt; mk decode --in b.txt
exit=0
--- stdout
xpub:                xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8
origin_fingerprint:  3442193e
origin_path:         
policy_id_stubs:     00000000
chunks:              2 (long)
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R32
$ printf '\xef\xbb\xbf%s\n%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx | mk verify --in -
exit=2
--- stdout
--- stderr
error: invalid HRP (not echoed); an mk1 string starts with mk1
### O32
$ printf '%s\n%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx | mk verify --in -
exit=0
--- stdout
OK: mk1 string(s) decode cleanly (and any --xpub / --origin-* / --policy-id-stub / --from-md1 inputs match)
--- stderr
### R33
$ printf '\xef\xbb\xbf\xef\xbb\xbf%s\n%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx | mk decode -
exit=2
--- stdout
--- stderr
error: invalid HRP (not echoed); an mk1 string starts with mk1
### R34
$ mk decode "$(printf '\xef\xbb\xbf')mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm" mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx
exit=2
--- stdout
--- stderr
error: invalid HRP (not echoed); an mk1 string starts with mk1
### R35
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; { printf '\xef\xbb\xbf'; cat k.txt; } > kb.txt; mk encode --keys - --policy-id-stub 00000000 < kb.txt > a.out 2>&1; mk encode --keys k.txt --policy-id-stub 00000000 > b.out 2>&1; cmp -s a.out b.out && echo same
exit=0
--- stdout
same
--- stderr
### R36
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; printf '\xef\xbb\xbfmd1yqpqqxqq8xtwhw4xwn4qh\n' > mb.txt; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > m.txt; mk encode --keys k.txt --from-md1-set - < mb.txt > a.out 2>&1; mk encode --keys k.txt --from-md1-set m.txt > b.out 2>&1; cmp -s a.out b.out && echo same
exit=0
--- stdout
same
--- stderr
### R37
$ printf '\n%s\r\n\n%s\r\n\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx | mk decode - | head -2
exit=0
--- stdout
xpub:                xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8
origin_fingerprint:  3442193e
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R40
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys k.txt --policy-id-stub 00000000 --out -; r=$?; test -e ./- && echo 'a file ./- exists'; exit $r
exit=0
--- stdout
a file ./- exists
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### O40
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys k.txt --policy-id-stub 00000000; r=$?; test -e ./- && echo 'a file ./- exists'; exit $r
exit=0
--- stdout
mk1qptfwppqqsqsqqqqqq6yyxf7lcqcpqyqsqyqfz9jrc6yyxf7gl76e0g0zztsgwmccc7zps6w7nke5yganqqy0tgk9qk857cyf5m287ee7jv9
mk1qptfwpppuc3kzsgrtfuyvc4y5g9xt0m24wdwnznvq69gr3fwfvpjcra4gqx8qm8ue3t95hqukgdke8s59jezrel
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R41
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys k.txt --policy-id-stub 00000000 --json --out -; r=$?; echo; test -e ./- && echo 'a file ./- exists'; exit $r
exit=0
--- stdout
{"card_count":1,"cards":[{"chunk_count":2,"code_variant":"long","mk1_strings":["mk1qptfwppqqsqsqqqqqq6yyxf7lcqcpqyqsqyqfz9jrc6yyxf7gl76e0g0zztsgwmccc7zps6w7nke5yganqqy0tgk9qk857cyf5m287ee7jv9","mk1qptfwpppuc3kzsgrtfuyvc4y5g9xt0m24wdwnznvq69gr3fwfvpjcra4gqx8qm8ue3t95hqukgdke8s59jezrel"],"origin_fingerprint":"3442193e","origin_path":"0'"}],"schema_version":1}

a file ./- exists
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R42
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys - --policy-id-stub 00000000 --out - < k.txt; r=$?; test -e ./- && echo 'a file ./- exists'; exit $r
exit=0
--- stdout
a file ./- exists
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### O42
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys - --policy-id-stub 00000000 < k.txt; r=$?; test -e ./- && echo 'a file ./- exists'; exit $r
exit=0
--- stdout
mk1qptfwppqqsqsqqqqqq6yyxf7lcqcpqyqsqyqfz9jrc6yyxf7gl76e0g0zztsgwmccc7zps6w7nke5yganqqy0tgk9qk857cyf5m287ee7jv9
mk1qptfwpppuc3kzsgrtfuyvc4y5g9xt0m24wdwnznvq69gr3fwfvpjcra4gqx8qm8ue3t95hqukgdke8s59jezrel
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R43
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys k.txt --policy-id-stub 00000000 --out ./-; r=$?; test -f ./- && echo 'a file ./- exists'; exit $r
exit=0
--- stdout
a file ./- exists
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R44
$ mk vectors --out -; r=$?; test -d ./- && echo 'a directory ./- exists'; exit $r
exit=0
--- stdout
a directory ./- exists
--- stderr
wrote 41 vector file(s) to -
### R45
$ mk gen-man --out -; r=$?; test -d ./- && echo 'a directory ./- exists'; exit $r
exit=0
--- stdout
a directory ./- exists
--- stderr
### R50
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; printf old > r.txt; mk encode --keys k.txt --policy-id-stub 00000000 --out r.txt 2>&1 >/dev/null | grep -c '^mk: replaced r.txt$'
exit=1
--- stdout
0
--- stderr
### R51
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; printf old > r.txt; mk encode --keys k.txt --policy-id-stub 00000000 --out r.txt; r=$?; cat r.txt; exit $r
exit=0
--- stdout
mk1qptfwppqqsqsqqqqqq6yyxf7lcqcpqyqsqyqfz9jrc6yyxf7gl76e0g0zztsgwmccc7zps6w7nke5yganqqy0tgk9qk857cyf5m287ee7jv9
mk1qptfwpppuc3kzsgrtfuyvc4y5g9xt0m24wdwnznvq69gr3fwfvpjcra4gqx8qm8ue3t95hqukgdke8s59jezrel
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R52
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys k.txt --policy-id-stub 00000000 --out n.txt 2>&1 >/dev/null | grep -c replaced
exit=1
--- stdout
0
--- stderr
### R53
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; printf old > 'a b.txt'; mk encode --keys k.txt --policy-id-stub 00000000 --out 'a b.txt' 2>&1 >/dev/null | head -1
exit=0
--- stdout
note: stdout is watch-only — public keys only, cannot spend
--- stderr
### R54
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; printf old > ./-r.txt; mk encode --keys k.txt --policy-id-stub 00000000 --out=-r.txt 2>&1 >/dev/null | head -1
exit=0
--- stdout
note: stdout is watch-only — public keys only, cannot spend
--- stderr
### R55
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; f=$(printf 't\tb.txt'); printf old > "$f"; mk encode --keys k.txt --policy-id-stub 00000000 --out "$f" 2>&1 >/dev/null | head -1
exit=0
--- stdout
note: stdout is watch-only — public keys only, cannot spend
--- stderr
### R56
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; printf old > t.txt; ln -s t.txt l.txt; mk encode --keys k.txt --policy-id-stub 00000000 --out l.txt 2>&1 >/dev/null | head -1; test -L l.txt && echo 'l.txt is still a link'
exit=0
--- stdout
note: stdout is watch-only — public keys only, cannot spend
l.txt is still a link
--- stderr
### R57
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' '[3442193e/0h/1]xpub6ASuArnXKPbfEwhqN6e3mwBcDTgzisQN1wXN9BJcM47sSikHjJf3UFHKkNAWbWMiGj7Wf5uMash7SyYq527Hqck2AxYysAA7xmALppuCkwQ' > k2.txt; printf old > r.txt; mk encode --keys k2.txt --policy-id-stub 00000000 --out r.txt
exit=0
--- stdout
--- stderr
card 1 of 2: lines 1-2
card 2 of 2: lines 3-4
note: stdout is watch-only — public keys only, cannot spend
### R58
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; printf old > r.txt; mk encode --keys k.txt --policy-id-stub 00000000 --json --out r.txt
exit=0
--- stdout
{"card_count":1,"cards":[{"chunk_count":2,"code_variant":"long","mk1_strings":["mk1qptfwppqqsqsqqqqqq6yyxf7lcqcpqyqsqyqfz9jrc6yyxf7gl76e0g0zztsgwmccc7zps6w7nke5yganqqy0tgk9qk857cyf5m287ee7jv9","mk1qptfwpppuc3kzsgrtfuyvc4y5g9xt0m24wdwnznvq69gr3fwfvpjcra4gqx8qm8ue3t95hqukgdke8s59jezrel"],"origin_fingerprint":"3442193e","origin_path":"0'"}],"schema_version":1}
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R59
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys k.txt --policy-id-stub 00000000 --out k.txt
exit=8
--- stdout
--- stderr
error: the --out file is the same file as the --keys file, so writing the card would replace the input mk is reading. Write to a new name.
### R60
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys - --policy-id-stub 00000000 --out k.txt < k.txt; r=$?; cat k.txt; exit $r
exit=8
--- stdout
[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw
--- stderr
error: the --out file is the same file as standard input (--keys -), so writing the card would replace the input mk is reading. Write to a new name.
### R61
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mkdir d; mk encode --keys k.txt --policy-id-stub 00000000 --out d
exit=32
--- stdout
--- stderr
mk: cannot write the output: the --out file: Is a directory (os error 21)
### R62
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys k.txt --policy-id-stub 00000000 --out /dev/stdout
exit=0
--- stdout
mk1qptfwppqqsqsqqqqqq6yyxf7lcqcpqyqsqyqfz9jrc6yyxf7gl76e0g0zztsgwmccc7zps6w7nke5yganqqy0tgk9qk857cyf5m287ee7jv9
mk1qptfwpppuc3kzsgrtfuyvc4y5g9xt0m24wdwnznvq69gr3fwfvpjcra4gqx8qm8ue3t95hqukgdke8s59jezrel
--- stderr
note: stdout is watch-only — public keys only, cannot spend
### R63
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys - --policy-id-stub 00000000 --out /dev/stdin < k.txt
exit=8
--- stdout
--- stderr
error: the --out file is the same file as standard input (--keys -), so writing the card would replace the input mk is reading. Write to a new name.
### R64
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys /dev/stdin --policy-id-stub 00000000 --out k.txt < k.txt; r=$?; wc -l < k.txt; exit $r
exit=8
--- stdout
1
--- stderr
error: the --out file is the same file as the --keys file, so writing the card would replace the input mk is reading. Write to a new name.
### R65
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; f=/dev/shm/mk-stdio-r65-$$; printf old > "$f"; mk encode --keys k.txt --policy-id-stub 00000000 --out "$f" 2>&1 >/dev/null | grep -c '^mk: replaced '; rm -f -- "$f"
exit=0
--- stdout
0
--- stderr
### R66
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys - --policy-id-stub 00000000 < k.txt >> k.txt; r=$?; wc -l < k.txt; exit $r
exit=8
--- stdout
1
--- stderr
error: standard output is the same file as standard input (--keys -), so the card would go into the file mk reads its input from. A > redirect empties that file before mk starts, so check that it still holds what you expect. Write to a new name.
### R67
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > m.txt; mk encode --keys k.txt --from-md1-set - --out m.txt < m.txt; r=$?; head -c 4 m.txt; echo; exit $r
exit=8
--- stdout
md1y
--- stderr
error: the --out file is the same file as standard input (--from-md1-set -), so writing the card would replace the input mk is reading. Write to a new name.
### R70
$ mk encode --keys -k.txt --policy-id-stub 00000000 2>&1 | grep -c -- '--keys=VALUE or ./VALUE'
exit=1
--- stdout
0
--- stderr
### R71
$ mk decode --in -lead.txt
exit=64
--- stdout
--- stderr
error: unexpected argument at position 3 (not echoed)

Usage: mk decode [OPTIONS] [MK1_STRINGS]...

For more information, try '--help'.
### R72
$ printf '%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > ./-lead.txt; mk decode --in=-lead.txt | head -1; mk decode --in ./-lead.txt | head -1
exit=0
--- stdout
xpub:                xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8
xpub:                xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8
--- stderr
note: stdout is watch-only — public keys only, cannot spend
note: stdout is watch-only — public keys only, cannot spend
### R73
$ printf '%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > card.txt; mk derive --in card.txt --index -1
exit=64
--- stdout
--- stderr
error: unexpected argument at position 5 (not echoed)

Usage: mk derive [OPTIONS] <--path <PATH>|--index <INDEX>> [MK1_STRINGS]...

For more information, try '--help'.
### R74
$ mk decode -lead
exit=64
--- stdout
--- stderr
error: unexpected argument at position 2 (not echoed)

Usage: mk decode [OPTIONS] [MK1_STRINGS]...

For more information, try '--help'.
### R75
$ printf '%s\n' mk1qp2ukvpqqsqsqqqqqq6yyxf7lcqqfz9jrcqqqqqqsu7llqwq9af9vglarlj3vl4v8f26qjw785c5hdpwugnllmfh65yqxsrj3qf9n5j3z8mm mk1qp2ukvpp8x3kqyeszkta4m6pl0je8gpvc5fapd24ylkzmug9pchglayushp9wtxtfqv5v0vv6dz5uhx > card.txt; mk decode --in=card.txt -z
exit=64
--- stdout
--- stderr
error: unexpected argument at position 3 (not echoed)

Usage: mk decode [OPTIONS] [MK1_STRINGS]...

For more information, try '--help'.
### R76
$ printf '%s\n' '[3442193e/0h]xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw' > k.txt; mk encode --keys k.txt --policy-id-stub 00000000 --out -o.txt
exit=64
--- stdout
--- stderr
error: unexpected argument at position 7 (not echoed)

Usage: mk encode [OPTIONS]

For more information, try '--help'.
### R77
$ mk vectors --out -v
exit=64
--- stdout
--- stderr
error: unexpected argument at position 3 (not echoed)

Usage: mk vectors [OPTIONS]

For more information, try '--help'.
