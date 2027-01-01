# Changelog

All notable changes to the `mk-cli` crate (the standalone `mk` binary) are
documented here. `mk-cli` versions independently of the `mk-codec` library; this
file is the source of truth for `mk-cli` release notes.

The format is loosely based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this crate adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.27.0] — 2027-01-01

This minor release changes the path and output checks a script can encounter.
The mk1 format and mk-codec 0.10.0 are unchanged.

- `mk encode` warns about an unusual path before writing the card. The advice
  distinguishes a path in a key record from one typed in a shell.
- `mk repair` counts corrected characters from 1 after the `mk1` prefix.
- A refusal to write a conflicting key now names the public key, path and master
  fingerprint to check in the original wallet.
- An output conflict with a member of an md1 set identifies the input by its
  position in the set. On Windows, `--out` warns that owner-only permissions
  cannot be enforced.
- The command uses md-codec 0.56.0 and mnemonic-io-lib 0.2.0.

## [0.26.0] — 2027-01-01

### Added

- `mk encode --short-path` writes the path in its short form.

## [0.25.0] — 2026-12-31

Next release: 0.25.0

- Use the same input numbering for repeated policy files, describe redirected JSON as output and clarify duplicate-key mismatches.

- Clarify multiple wallet ties, ignored separators and directory errors. Omit usage lines that advertise hidden options.

- Explain missing hardening marks in records separately from shell input. Name repaired card groups and avoid claiming a card was written before the write succeeds.

- Clear the argument warning’s private word and argument buffers after checking them. Shell history and the process command line are still exposed.

`mk verify --help` distinguishes a membership mismatch from invalid policy input and documents the public-key requirement.

The printed `mk repair` report counts characters from 1 after `mk1`. JSON position offsets still start at 0.

When a card violates a master or depth-one fingerprint rule, mk explains how to check the original wallet before remaking the card.

**`mk encode --from-md1` and the other places that take a policy card read `md1` cards with keys in their new form, which holds the parent fingerprint of each key.** It does not read such cards made by earlier releases of `md` and `mnemonic`: make them again.

**Fix (secret): an argument that holds an `ms1` string or a BIP-39 phrase is warned about on stderr, with the history purge block, on every verb.** An `ms1` string with up to four wrong characters is warned about too. `mk` takes neither; exit codes and stdout are unchanged. The warning says that every user of the machine can read a running command's arguments. An earlier entry here said that `PR_SET_DUMPABLE` kept other users from reading `/proc/$PID/cmdline`: that was wrong.

**Fix (secret): the text about a secret in the shell history no longer runs a script that rewrites the history, and no longer promises that the secret is gone.** It says that the shell may have kept the command and the secret; that for a secret that guards real money the safe way is a new one, since copies can stay behind that nobody finds; one line for bash and zsh and two for fish, to take the command out (in fish the answer is the number of every line that shows the command, each typed twice with two dots, as in `1..1` or `1..1 2..2`); on macOS, to open the main history file by name and to delete the copies that Terminal keeps for each window; and that your editor, your shell or a backup can hold a copy.

### Changed

- `mk` reads key cards (`mk1`) whose path is in the short form. Earlier releases refuse such a card.
- Refused now: an `mk1` card with a path of the 14 standard ones written out, a number written in more bytes than it needs, a string without content, or a key that breaks a BIP 32 rule. `mk` and `mnemonic` never made one of version 1.
- `mk decode` and `mk inspect` say when a card has its path in the short form; their `--json` has `short_path`.
- **`mk address` gives addresses for a tied card only when the card names the wallet of its key alone**, of the address type that is printed. A card that names another wallet is refused (exit 2) and no flag changes that; the refusal says how `md address` gives the wallet's addresses. For a card that names no wallet, a note says that these are the addresses of the key alone, with their type and network. For a card that names other wallets as well, a note says which one the addresses are of. A card at 45h is refused like one at 48h or 87h.
- A card of version 0 is refused as before, and a note says that this is no fault and that `mk` 0.23.0 reads it. A card with the reserved bit gets a note that it may come from a newer `mk`.
- A card that breaks a key rule at depth 0 or 1 is refused by every verb (exit 2), and nothing of it is printed.
- An error names the string at fault, `string 2 of 3, in the order given`, and counts a character's position from 1 after `mk1`. A missing string, a string given twice and strings of several cards are called that. The same for the md1 strings of `--from-md1`.
- The refusal of an origin path without its hardening marks, and of a coin type that is not the key's, no longer propose a path: they say where to look it up. In a key file the keys are named `key 2 of 3 (fingerprint ...)`.
- The refusal of an xpub whose prefix does not fit its path keeps the path and prints the same key without the prefix.
- `mk encode` and every verb that reads a card warn when the origin fingerprint is 00000000 (not known) at a path of two steps or more, and when the coin type of the path is not that of the key or is neither 0h nor 1h.
- The note on corrected characters counts the strings of the card from 1 and names `mnemonic repair`.
- `--json`: `encode` has `wallet_ties`; `decode`, `inspect`, `verify`, `address` and `derive` have `corrected` and `corrections` (`[{"string": 1, "characters": 2}]`).
- `--tie` and `--origin-fingerprint` take `0x` before the value, as `--chunk-set-id` does. The refusals that say `(not echoed)` show no character of what was typed.
- `mk verify` with nothing to compare says so in its OK line.
- `mk encode --out /dev/stdout` with stdout closed exits 32.
- `mk gen-man` and `mk vectors --out` refuse a name that is a link or not a regular file (exit 8), replace a file as a whole, and say how many they replaced.
- The help says what correction does and where it ends.
- `mk encode` without a policy card says that it took the path and the fingerprint as given; with a policy card that holds no fingerprint for the key, that it took the fingerprint as given. `mk address` on a card that names no wallet says to compare an address with the wallet before using any.
- `mk verify` with a policy card says when no fingerprint was compared, on stderr and in its OK line; an entry of `membership` in `--json` has `fingerprint_compared`.
- `mk encode` refuses (exit 2) a path that begins with 352 or 270028 where a hardened step has no hardening mark, as it does for the other purposes; `--path-exact` takes it, and the verbs that read a card say so.
- The note on a card of version 0 and both README files say where to download `mk` 0.23.0.
- `mk encode` and `mk verify` say what took the place of `--policy-id-stub`. The flag stays refused (exit 64).

## [0.24.0] — 2026-12-26

Next release: 0.24.0

**Breaking: `mk1` is at version 1. This release refuses the cards of earlier ones (`mk1 version 0 is not one this release reads (it reads 1)`) and earlier ones refuse its cards. Make a card again from its key.**

### Changed

- **`mk encode` asks which wallet the card names.** `--from-md1` and `--from-md1-set` need a policy card that holds every key, and work out the wallet's 4-byte tie; a policy card that lacks a key is refused (exit 2), where a template's id was written before. `--tie HEX` replaces `--policy-id-stub`, which is gone. The new `--untied` makes a shorter card that names no wallet. Without any of them: exit 64. A note on stderr says what the card names.
- One tie from two sources is one tie; the refusal "is bound twice" is gone, and the order of the sources no longer changes the card.
- **`mk verify`** takes `--tie`, `--untied` and the new `--from-md1-set`. A policy card must hold every key (exit 2). A card that names no wallet passes when its key and path are the policy's, and `mk` says that only they were compared. A further tie on the card is a note. In `--json`, `membership` rows are `wallet_tie` with `checked` or `key_only`.
- `decode` and `inspect` print `wallet_ties` in place of `policy_id_stubs`, also in `--json`.
- The chunk-set id is always the one of the card's content; the id that `mnemonic bundle` made from the old value and the slot number now gets the same warning as any other pinned id, and `bundle_stamped` is gone from `mk verify --json`.
- md-codec is 0.54.0 with its `derive` feature, for `compute_wallet_tie`.

## [0.23.0] — 2026-12-24

Next release: 0.23.0

- `mk encode` refuses (exit 2) an origin path that begins with 44, 45, 48, 49, 84, 86 or 87 where the purpose, coin type, account or (for 48) script type has no hardening mark (under 45 only the purpose counts), from `--origin-path` and from `--keys` or `--in` records. A shell takes the `'` marks out of an unquoted path, so `m/48'/1'/0'/2'` arrived as `m/48/1/0/2` and got a card. The steps below those are unhardened and are not looked at. The new flag `--path-exact` makes the card and says so on stderr.
- The verbs that read a card (`decode`, `inspect`, `verify`, `address`, `derive`, `repair`) say on stderr that such a path has an unusual form. Exit codes are unchanged.
- Read verbs skip a line of `--in` or stdin input whose first non-blank character is `#`, so `mk repair` text output can be read back.
- `mk decode` and `mk encode --json` report `code_variant` `mixed` when the strings of one card do not all use one BCH code.
- `mk derive` warns on stderr when the card path's coin type disagrees with its key.
- `mk address --count 0` is refused (exit 64).
- Correction notes and `mk repair` reports number a chunk by its header, not by its place in the input.
- In `mk repair --json`, each repair now has a zero-based `input_index` for the supplied string. `chunk_index` is the zero-based index from the corrected header (0 for a single string), or `null` if that header cannot be read. The schema version remains 1. Text reports identify unreadable headers by one-based input position.
- A `--keys` record that is not in `[fingerprint/path]xpub` form is refused without giving its length, and a record path that does not parse gives a reason where possible (an out-of-range child number and the record itself are not shown).
- `--force-chunked` and `--force-long-code` given with `=value` get the same refusal as the bare flag, and no "similar argument" tip names a hidden flag.

## [0.22.0] — 2026-12-24

Next release: 0.22.0

### Changed

- **A path's coin type must agree with its key's network.** `mk encode` (each key against its origin path) and `mk address` (the card's path against its key) refuse, exit 8, when the coin type (`0h` mainnet, `1h` test network; after 44h, 48h, 49h, 84h, 86h, 87h, 352h or 270028h) is of the other network than the xpub or tpub. No card is written or changed. The refusal says to look the path up first, and names the way out for a mistyped path, for a wallet on the key's network, for a wallet on the path's network and for a new wallet. The new flag `--accept-coin-type-mismatch` goes on and prints one warning per key; cards and addresses are otherwise unchanged. A script that mints or reads such a card needs the flag.

### Fixed

- **`mk encode --out` refuses a FIFO other users could have opened** (mnemonic-io-lib 0.1.7, was 0.1.3): a FIFO another user owns, one of your own whose mode gives group or other any bit (`use a new FIFO made with mkfifo -m 600`), or a character device neither you nor root owns, exit 32.

## [0.21.0] — 2026-12-23

Next release: 0.21.0

### Changed

- **One version rule**: an unread version is named (`mk1 version <N> is not one this release reads (it reads 0)`), and so are a content version that differs from the strings', an unread type and set reserved bits.
- `mk repair`: a corrected string that the rule refuses is printed with one stderr line `repair: corrected, but ...` and exit 22, and its set is not put together; a set among the strings that are read is still checked, and refused with nothing printed when it does not fit. With nothing corrected the refusal is exit 2 with nothing on stdout, in the codec's own words.
- `--from-md1` reads `md1` of version 1 (md-codec 0.50.0, a git pin, with the miniscript patch md uses). An older `md1` card and one with an unknown field are refused in the codec's own words; the message "reads md1 wire version 4 only" is gone.

## [0.20.0] — 2026-12-14

Next release: 0.20.0

### Changed

- Successful `verify --from-md1 --json` output now includes a `membership` entry per policy, distinguishing a checked key slot from a stub comparison. A mismatch against an omitted origin now explains how to preserve the existing backup while preparing a replacement.
- `--xpub` and key-file values that fail to parse are refused with the fixed text `invalid xpub (not echoed). Supply an extended public key exported by the wallet.`; the first four characters and the length are no longer printed (MK-02).
- `mk encode --out` refuses a name that is the process's own redirected stdout (`/dev/stdout`, `/dev/fd/1`) when it is the same file as an input, exit 8 (MK-01; macOS-relevant).
- mk-cli requires mk-codec 0.7.0 (`encode_path` is fallible); the card bytes are unchanged.
- `mk-codec` `InvalidSymbol` is class-mapped with the other string-layer errors (MK-10).

- **Usage and file errors no longer print argument text** (MKE-W1..W4). A usage error names the argument's position, not its text; a file error names the file by its flag. Exit codes are unchanged.

### Fixed

- **stdin and `--out` follow the constellation script contract** (§6j J2, J3, J4, J6, J8, J10). Two `-` in one command (`mk decode - -`, `mk encode --keys - --from-md1-set -`) are refused, exit 64, where stdin was read once or the run failed at 2. A read from stdin at a terminal first prints one line naming what it reads, for example `mk: reading the mk1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)`; what is typed stays visible. One leading UTF-8 byte-order mark is removed from an mk1 file or stdin (it failed at 2). `mk encode --out -` is stdout (it wrote a file named `-`), and `--json --out -` is refused, exit 64. Replacing an existing `--out` file prints `mk: replaced <FILE>` on stderr. `mk encode --keys - --out F < F` now replaces F (it was refused, exit 8): stdin is never the same file as an `--out` path. A value that begins with `-` after an option gets a tip, `write it as <flag>=VALUE` (and `or ./VALUE` for a file or directory).
- **`--in -` and `--from-md1-set -` read stdin** (§6j J1, bh-mk-I7). `--in -` on decode, inspect, verify, address, derive and repair, and `mk encode --from-md1-set -`, used to open a file named `-` and exit 32. A file named `-` is `./-`.

## [0.19.0] — 2026-12-01

Next release: 0.19.0

### Changed

- **`mk repair` is hidden and deprecated** in favour of `mnemonic repair`
  (mnemonic-toolkit `design/SPEC_repair_move.md` §6.1). It still runs with
  the same flags, stdout and exit status. It no longer appears in `mk --help`,
  `gen-man` or `gui-schema` (which now skips every hidden verb);
  `mk repair --help` leads with `Deprecated: use \`mnemonic repair\` (it takes
  the same mk1 strings).`; every run that parses prints one line, last on
  stderr: `note: \`mk repair\` is deprecated and will be removed in a later
  release; use \`mnemonic repair\`, which takes the same mk1 strings and exits
  the same way.` This holds under `--json` too: the report stays on stdout
  and stderr carries only the note. A usage error prints clap's error alone.
  Do not merge before a toolkit release carries T1 (§6.2).

- **BREAKING: `mk encode --force-chunked` and `--force-long-code` are refused**
  (exit 64) instead of silently doing nothing, and are hidden from
  `mk encode --help`, `gen-man` and `gui-schema`. mk-codec has always chosen
  single-string or chunked output, and the regular or long BCH code, from the
  card's size; the flags never changed a card. The error names the flag:
  `error: --force-chunked has no effect: mk encode picks single-string or chunked output from the card's size; drop the flag`
  (and the `--force-long-code` equivalent). Dead-code sweep row mk-1.

## [0.18.0] — 2026-11-30

Next release: 0.18.0

### Changed

- **BREAKING: exit codes follow the constellation exit-code spec**
  (mnemonic-engrave `design/SPEC_constellation_exit_codes.md`, revision 5, all
  eleven decisions as recommended). 0 is success; 64 a bad command line (nothing
  ran); 101 an internal error; otherwise the status is a SUM of 1 (a check said
  no), 2 (an input is invalid), 4 (verify before trusting), 8 (refused), 16 (a
  correction was applied) and 32 (a file or stdout failed). `mk --help` ends with
  the legend. What moved:
  - a `verify` mismatch: 4 -> **1**; `encode` with a key that is not a cosigner
    of its keyed `--from-md1` policy, or an origin that contradicts that policy's
    slot: 64 -> **1**;
  - an invalid card: 1 -> **2** on every verb; an unsupported (newer) version:
    3 -> **2**; an input channel that yields nothing (an empty `--in` file or
    stdin): 64 -> **2**, while naming no input at all stays **64** (a missing
    argument, refused before anything is read); a malformed xpub, xprv given
    as `--xpub`, fingerprint, origin path, stub, `--chunk-set-id` or key-file
    record: 64 -> **2**; a multisig or fixed-key card given to `address`/`derive`,
    and a card whose address type cannot be inferred: 64 -> **2**;
  - `encode` output that is one of its inputs, and `address --network` that
    disagrees with the xpub: 64 -> **8**;
  - an input file that cannot be read: 64 -> **32**; a failed `encode --out`
    write: 1 -> **32**; any other I/O error: 1 -> **32**; a stdout that cannot
    take the output ADDS 32 to the verb's code (it used to turn 0 or 5 into 1);
  - an internal serialization failure: 64 -> **101**;
  - `repair`: a correction 5 -> **16** (an incomplete set too: the rest of the
    set verifies it when reassembled, and the warning now says so). `repair`
    now decodes what it prints: a string that is not an mk1 chunk is printed
    with an error line and adds **2** (it used to exit 0); a complete chunk set,
    a chunked set of one included, that does not decode is **2** with nothing
    printed, corrected or not; a single (not chunked) string that does not
    decode is **2** with nothing printed when clean, and when corrected is
    printed with a "do not trust it" error at **22** (16 + 4 + 2: nothing
    checks a single string's correction a second time). A corrected single
    string that decodes would be 20, but no single-string mk1 decodes (it
    cannot hold a 65-byte xpub), so 20 does not occur in `mk`. A string whose
    chunk header does not parse follows the same rule: **2** with nothing
    printed when clean, printed at **22** when corrected. Strings that are not
    one card's chunk set (a chunk given twice, more chunks than the set
    declares, an index out of range, chunks that disagree on the set's size)
    are **2** with nothing printed and the reason on stderr; they used to be
    reported as an incomplete set at 0 or 16. Short sets under different
    chunk-set ids that declare one size and together cover every index of it
    (one set split by a miscorrected id, or chunks of two cards mixed) are
    **2** with nothing printed, as `md` refuses chunks of two cards (Brian's
    ruling of 2026-11-26, exit-code spec §2b item 3); they used to be read as
    separate incomplete sets at 0 or 16. Short sets that do not cover their
    size stay separate incomplete sets, and a complete card in the batch never
    counts. Only a short set of distinct chunks keeps the 16 and its "verifiable when the rest of the set is
    reassembled" warning. A card `mk verify` calls invalid is still printed,
    at **2** (**18** when corrected). `repair --json` gains two additive
    fields after `kind`: `"not_a_card": {"kind", "message"}` at 22 (ms's
    field), and `"incomplete": true` for a short set;
  - `decode`, `inspect`, `address` and `derive` on a card that `mk verify`
    calls invalid (it fails the mk-codec 0.6.0 key-origin rules): 0 -> **2**.
    The card is still printed, with its warning;
  - `decode`, `verify`, `inspect`, `address` and `derive` exit **16** (plus any
    other bit) when they used a BCH-corrected card; the output is unchanged.
  - The JSON error envelope's `exit_code` is the process's exit status (a bit
    sum), and new error `kind`s name the class: `InvalidInput`, `Mismatch`,
    `Refused`, `Internal` (and `IoError` for input files).
  - `verify --json` gains an additive `"corrected": true|false` field: true
    when the card was read after a BCH correction (the exit status then has
    16 set).
  - Every verb's `--help` ends with an "Exit status:" line naming the codes
    that verb can return.
  - An md-codec error from `--from-md1` is classified per variant, as `md`
    classifies it: 2, except the two only a bug reaches (`ChunkSetEmpty`,
    `Codex32EncodeError`), which are 101. An mk-codec error variant this
    build does not know is 101, not 2.
  - **Windows:** a closed stdout (`>&-`) is detected only on Unix (the probe
    runs from `.init_array`/`__mod_init_func`). On Windows a closed stdout
    still exits 0 with the output lost; a stdout write error that does reach
    `mk` still adds 32.

- **A non-ASCII character in an md1 string is refused on `--from-md1`, `--from-md1-set` and `mk verify --from-md1`**
  (bug hunt 2026-11-25 mk#3). md-codec 0.42.0 (the newest on crates.io, which mk-cli resolves) read U+0171 as `q`,
  so an md1 the sibling `md` refuses bound as the card it aliases, exit 0. mk-cli now refuses it itself (exit 2,
  `md1 input rejected: codex32 decode error: character 'ű' not in codex32 alphabet`, as md-codec 0.48.5 says).
- **A wire-version-8 md1 names the limit** (bug hunt 2026-11-25 mk#1). Still refused (exit 2); the error now adds
  that this mk reads md1 wire version 4 only, and that `--policy-id-stub` skips the cosigner and origin checks.
  The md-codec pin cannot move until a release that reads wire version 8 is published on crates.io (FOLLOWUPS
  `mk-cli-md-codec-pin-unpublished`).
- **`mk verify --from-md1` checks the card's key against the policy's keys, not only its stub** (bug hunt
  2026-11-25 mk#2). A card minted with a bare `--policy-id-stub` for a key that is not a cosigner (or with an origin
  that contradicts the policy) used to verify `OK ... inputs match`, exit 0, while `mk encode` refuses the same
  pair. Against a `--from-md1` policy: a complete key list that does not hold the card's key is now a mismatch
  (exit 1, `verify mismatch on cosigner: ...`, `--json` field `cosigner`); a slot holding the key whose origin path
  or master fingerprint contradicts the card is a mismatch on `origin_path` / `origin_fingerprint` (exit 1); a key in
  two slots is a mismatch on `cosigner`. A keyless template, or a partial key list that does not hold the key, cannot
  decide membership: only the stub is compared, as before, and a stderr `note: ... only its stub was compared; that
  does not show this card's key is one of its cosigners` says so. The OK line is unchanged.
- **A mis-pasted extended private key is refused without being echoed** (bug hunt 2026-11-25 mk#4). An xprv/tprv
  or SLIP-0132 private form (yprv, zprv, Yprv, Zprv, uprv, vprv, Uprv, Vprv) given to `mk encode --xpub`, in a
  `--keys`/`--in` key file (any record shape), or to `mk verify --xpub` used to be quoted in full in the error and in
  the `--json` envelope (`invalid xpub "xprv9s21…"`). It is now refused (exit 2, as the other invalid-key refusals) with a fixed message
  that names the mistake and never quotes the value. Other unparsable key text given to `--xpub` is named by its
  first four characters and its length (`invalid xpub (begins "xpub", 111 characters): ...`) instead of being quoted
  whole. A `--keys`/`--in` key-file record (a WIF, a seed phrase or any other line of the wrong file) is not quoted
  back: its errors name the file, the line and the shape of the problem, except that a `[fp/path]<key>` record whose
  key is not a valid xpub still shows the key's first four characters and its length (FOLLOWUPS
  `mk-bh1125-r2-m1-keyfile-four-char-head`).
- **`mk encode --keys/--in` and `--from-md1-set` refuse a bare carriage return, another Unicode line break or a
  byte-order mark after the first character, naming the line** (bughunt-1119 bh-mk-I3, bh-mk-I4). A leading
  byte-order mark and CRLF line ends are read as before; `--from-md1-set` now also accepts a leading byte-order mark
  (it used to drop the first md1 string silently). Any other CR, any of U+000B, U+000C, U+0085, U+2028, U+2029, and any
  U+FEFF after the first character is refused at exit 64 (2 since the exit-code change above) instead of silently dropping a key record or an md1 string.
- `mk encode` refuses a depth-0 xpub whose parent fingerprint is not 00000000 (exit 64 (2 since the exit-code change above)).
- `mk verify` reports a card whose depth-0 key is not a valid BIP 32 master, or whose depth-1 origin fingerprint is not the xpub's parent fingerprint, as invalid (exit 1 (2 since the exit-code change above), kinds `MasterParentFingerprintNonzero` / `MasterFingerprintMismatch` / `OriginParentFingerprintMismatch`).
- `mk decode`, `inspect`, `address` and `derive` still read such a card and warn on stderr (and exit 2 since the exit-code change above; `repair` too).
- Requires mk-codec 0.6.0.
- **`mk address` and `mk derive` refuse a fixed-key card** (bughunt-1119 bh-mk-C1). A card whose xpub has depth 0
  and an all-zero chain code (how the toolkit writes a single WIF key) has no child keys any wallet watches, so both
  commands now exit 64 (2 since the exit-code change above) right after the chunk-set-id warning, before anything else is checked, instead of printing
  addresses or a child xpub no wallet watches. The error prints a ready-to-paste `mnemonic convert --from xpub=...
  --to address --path m --script-type TYPE` command that shows the key's own address (with `--network NETWORK` for a
  test-kind xpub; `TYPE` and `NETWORK` are pre-filled from `--address-type` and `--network` when given), and says that
  a key in a multisig wallet takes its addresses from the md1 policy card (`md address`). A depth-0 BIP-32 master
  card (real chain code) is unchanged.
- **`mk derive` refuses an empty `--path`** (bughunt-1119 bh-mk-I18). `--path ''`, `m` and `m/` used to print the
  parent xpub labelled `child_xpub`; they now exit 64 (`derive needs at least one step`).
- `mk encode` refuses (exit 64 (1 since the exit-code change above)) a card whose origin path or master fingerprint contradicts the slot its keyed --from-md1 policy gives that key (complete or sparse key list; a slot that states no origin gives the template's standard origin, which the policy id commits to), and a policy that holds the key in two slots.
- `mk encode --keys`/`--in` refuses (exit 64 (2 since the exit-code change above)) a repeated record, one key under two origins, and one origin with two keys, naming both lines.
- `mk encode` refuses (exit 64 (2 since the exit-code change above)) a policy stub bound twice across --policy-id-stub, --from-md1 and --from-md1-set.
- **A failed `mk encode --out` write no longer destroys the existing file** (bughunt-1119 bh-mk-I1). The card is written to a temporary file beside FILE and renamed over it (mnemonic-io-lib 0.1.3), so a full disk or quota leaves the old file byte-identical, and FILE's directory must now be writable. The error is now `mk: cannot write the output: FILE: <error>`, saying whether FILE is unchanged, at exit 1 (32 since the exit-code change above) (was `error: --out FILE: <error>`, exit 64).
- **`mk encode` refuses an output that is one of its inputs** (bughunt-1119 bh-mk-I6). `--out` naming the `--in`, `--keys` or `--from-md1-set` file (the same path, a symlink or a hard link), or stdout redirected into one of them, exits 64 (8 since the exit-code change above) naming both, before anything is read or written; it used to replace or extend the input at exit 0.
- **`mk encode --json --out FILE` writes both** (bughunt-1119 T7). The mk1 strings go to FILE and the JSON to stdout, as in md and ms; before, FILE held the JSON and stdout was empty. With `--json`, a stdout that is one of the inputs or the `--out` file is refused (exit 64 (8 since the exit-code change above)).

## [0.17.0] — 2026-11-22

### Changed

- **Each mk1 string is printed once.** `mk encode` no longer repeats its strings on stderr as a grouped
  engraving card, and the `group size:` / `separator:` lines are gone (Brian 2026-11-22, reversing D4 of the
  constellation uniformity spec). `--group-size N` now groups stdout, on request; its default is `0`, so a plain
  `mk encode` prints on stdout exactly what it printed before. `--out FILE` receives the same bytes stdout
  would have carried. With `--keys` and two or more cards, stderr names each card's lines:
  `card <i> of <n>: lines <a>-<b>`. `--json` is unchanged.

## [0.16.0] — 2026-11-14

### Changed

- **A card made by `mnemonic bundle` no longer warns about its chunk-set id.** Its id is the bundle id (the first policy-id stub's leading 20 bits XOR the cosigner slot, 0-31), not one derived from its content; `mk decode`, `inspect`, `verify`, `derive`, `address` and `repair` now stay silent on it, and `mk verify --json` gains `chunk_set_id.bundle_stamped`. Re-minting such a card is not needed.

## [0.15.0] — 2026-11-14

### Changed

- **A stdout that cannot take the output no longer panics.** Every verb and
  `--help`/`--version` wrote with `println!`, which panicked (exit 101,
  "failed printing to stdout") on a full disk or `> /dev/full`. Now any stdout
  write error other than a closed pipe prints
  `mk: cannot write the output: <error>` on stderr and exits 1; a verb that was
  already failing keeps its own code. A reader that closes the pipe early
  (`mk address … | head -3`) only stops the output, and the exit code is the
  verb's own, not death by SIGPIPE (141) as in 0.14.0; on Windows, where
  SIGPIPE does not exist, this removes the closed-pipe panic.
  `tests/output_errors.rs`.

- **The multisig refusal of `mk address` now prints a command that runs.** The
  refusal for a BIP-48/BIP-87 cosigner card pointed at
  `mnemonic verify-bundle`, which exits 64 as printed and does not derive
  addresses. It now says to derive the wallet's addresses from its md1 policy
  card and every cosigner's mk1 card with
  `md address <MD1>... --from-mk1-file FILE`. Text only: the refusal and its
  exit code (64) are unchanged. `tests/cli_address.rs`.

## [0.14.0] — 2026-11-04

### Added — chunk_set_id verification and correction reporting (2026-08-31)

- **Read-side verbs warn when a card's stamped `chunk_set_id` disagrees with
  the id derived from its content.** `decode`, `inspect`, `verify`, `derive`
  and `address` recompute it on chunked input and warn on stderr, once per
  group; the exit code is unchanged. `mk inspect` also prints the stamped id,
  and `mk verify` carries the mismatch on its `OK:` line and in an additive
  `--json` `chunk_set_id` object (`schema_version` stays 1).
  `tests/csid_verification.rs`.
- **`mk encode --chunk-set-id` warns when the pinned value differs from the
  derived one** (the strings still mint, exit 0), and `mk repair` gives the
  same warning, with a mint-time clause, on its blessed re-verify path.
  `repair --json` is byte-identical. `tests/encode_repair_chunk_set_id_p2.rs`.
- **`mk decode` and `mk verify` report BCH corrections.** When correction fired
  while decoding, a stderr note names the per-chunk counts against the t=4
  ceiling and points at `mk repair`; silent otherwise, with exit, stdout and
  `--json` unchanged. A plate that has spent its correction budget no longer
  decodes as pristine without a word. `tests/decode_verify_correction_note.rs`.

### Changed — P3, the constellation CLI-uniformity cycle (SPEC §6a/§6b/§6c/§6f/§10)

- **BREAKING: `mk encode`'s stdout is the artifact, ungrouped, and nothing
  else.** It used to print space-5 grouped strings and, on the `--keys` path, a
  blank line between cards — so `mk encode | me sysw pack` could not read what
  `mk encode` had just written. Measured: the old default exits **4 on record 0**
  in `me sysw pack`; the new default exits **0**. If you were parsing the grouped
  form off stdout, take it from the new stderr card instead, or keep using
  `--json` (unchanged).

- **New: a stderr ENGRAVING CARD.** `mk` had no card, only the one-line
  output-class `note:`. `--group-size` / `--separator` now shape that card and no
  longer touch stdout. Its shape follows `ms`'s — the grouped string(s) first,
  then `group size:` and `separator:`, then the existing advisory, which is still
  the last line. The card also carries the blank line between cards that stdout
  gave up, so a `--keys` batch is still readable as N cards.

- **BREAKING: `--separator` is whitespace-only.** `hyphen` and `comma` (and the
  literals `-` and `,`) are refused at exit 64, with a message naming `space` as
  the replacement. `mk`'s own intake strips `-` and `,` happily, so a
  hyphen-grouped mk1 round-trips through `mk` — but `mt` strips whitespace and
  nothing else, and an operator carrying the habit between tools ends up with a
  card `mt` refuses, after the plates are cut.

- **BREAKING: an invalid artifact exits 1, not 2.** `md`, `ms` and `mnemonic`
  already do. **`mk repair` still exits 2** on any codec error — including an HRP
  mismatch, not only a BCH-uncorrectable card — and now returns it from its own
  bypass rather than through `CliError::Codec`. The miscorrection rejection
  (`SetReassemblyMismatch`, the funds fix) is untouched at **2**. `--json`
  envelopes are unchanged, including `mk repair --json`'s, which reports
  `exit_code: 2` to match the process.

### Added

- **`--in FILE`** on `encode`, `decode`, `inspect`, `verify`, `repair`,
  `address` and `derive`. On the reading verbs it is mk1 strings, one per line,
  with display separators stripped — so a card transcribed in grouped form
  re-ingests. On `encode` it is the key-record file, the same reader `--keys`
  uses; `--keys` is retained and the two are mutually exclusive.

- **`--out FILE`** on `encode`. Writes the artifact to a file **created 0600**,
  and **overwrites** an existing one — including tightening a target already at
  0644, which `OpenOptions::mode()` alone does not do. stdout is used when
  `--out` is not given. Note `mk vectors --out` and `mk gen-man --out` already
  existed and mean a **directory**; the two meanings are not unified.

- **`--from-md1-set FILE`** on `encode`, repeatable. Reads md1 strings from what
  `md encode` writes and binds their stubs exactly as repeated `--from-md1`
  does. Every line that is not an md1 string is skipped and display separators
  are stripped, so a file carrying a `chunk-set-id:` header, comments or grouped
  output all work. A file with no md1 string in it is refused rather than bound
  as nothing. Stubs bind in flag order: `--policy-id-stub`, then `--from-md1`,
  then `--from-md1-set`.

### Fixed

- `--in` on `encode` reports its own flag name. `keyfile::read_key_records`
  hard-coded `--keys` in three messages, which would have sent an operator to
  edit a flag they never typed.

### Fixed — the Minor/Nit pass from the six-lens review (2026-08-21)

- **`mk verify --from-md1` no longer reports a CORRECT card as failing.** Stub
  comparison was an ordered list compare, so the same card checked against the
  same policies in a different `--from-md1` order returned exit 4. Now compared
  as a **multiset** — same binding, order-independent — with a note on stderr
  when the order differs, since a re-mint in that order would be a different
  card on the wire. A false negative here invites re-engraving a good plate.

- **A batch mint failure names the record.** Parse errors already gave a line
  number; a failure *after* parsing did not, so an operator had to bisect an
  11-line key file. Now: `--keys record 3 ([73c5da0a/9']): xpub origin-path
  mismatch: …`.

- **The declared origin fingerprint is checked where the xpub proves it** —
  depth 0 (the xpub *is* the master) and depth 1 (its parent is). Most depths
  are uncheckable, because an xpub carries its parent's fingerprint rather than
  the master's; these two are not. It is the only mechanical check that a
  record is internally truthful, and it catches two same-depth cosigners
  crossed by hand. Skipped when the xpub's depth disagrees with the declared
  path, because then the structural mismatch is the real error — a case this
  fix's own first test caught it getting wrong.

- **Key files authored elsewhere are accepted or explained.** A UTF-8 BOM made
  the first record fail as "bad BIP-380 notation"; it is now stripped. A
  CR-only file (classic Mac) has no `\n`, so every record after the first
  vanished into line 1 — a SHORT BUNDLE, silently. Now refused by name.

- **`--from-md1` accepts display-grouped md1**, on both `encode` and `verify`.
  The stated cause was wrong on first writing: `md`'s DEFAULT separator is a
  space, and `md-codec`'s `unwrap_string` has always tolerated whitespace and
  `-`, so the default form round-tripped before this change. What was refused
  is `--separator comma`. The fix is real, the original explanation was not.
  (`verify` was also missed on the first pass and only `encode` got the
  normalization, so the two commands disagreed about the same string.)

- The SLIP-0132 normalization note no longer says `--xpub`; the xpub can arrive
  via `--keys`, and naming a flag the operator did not use is misleading.

### Fixed — phantom SPEC citations, and a guard so the class stays closed

A review found one doc comment citing `SPEC §3.5.4`, which does not exist.
Sweeping the class found **nine**: §3.5.2, §3.5.3, §3.5.4, §3.5.5, §3.5.6 (×2),
§3.5.7 (×2) and §1.1. (Said "eight" on first writing — the enumeration in the
same sentence lists nine, because `error.rs:3` carried two cites on one line.
Corrected 2026-08-21 after a review machine-counted it; the fourth wrong count
in this cycle, in the entry that exists because a count was wrong.) The mk SPEC's §3.5 is "Origin path encoding" and has no
subsections at all, and several of these cited CLI surfaces the format spec
never covered — so they were repointed at what actually governs them, or
plainly marked as governed by tests rather than by the spec.

**This is the second time.** A 2026-06-10 audit found four `§3.5.1` cites and
repointed them, leaving these eight. Fixing only the instance a reviewer
happens to notice is what left them the first time, so
`tests/spec_cites_resolve.rs` now resolves the citations in `crates/**/*.rs`
against the SPEC's real headings and fails on any that does not — a command
instead of a discipline. **Scope, stated precisely because the first version of
this sentence overclaimed "every citation":** it covers Rust sources only, so
cites in `design/**.md` are not checked — this repo's own
`design/FOLLOWUPS.md:151` carried a live `§3.5.5`, found by that review and
repointed to §10 by hand, since the guard cannot see it. Its first draft was also prefix-anchored and would have missed the
shape one of the nine actually had — a second cite on the same line with no
repeated `SPEC ` prefix — and excluded any line whose preceding token merely
ended with "md", swallowing `CLAUDE.md SPEC §x`. Both fixed; all three shapes
are now covered by an injection check. Cross-document cites (`md SPEC §8.1`,
`SPEC_v0_11_wire_format.md §1.4`) are out of scope and correct in-tree; the
first draft of the test flagged both, and two of its own explanatory comments.


### Fixed — from an independent six-lens adversarial review (2026-08-21)

- **`mk encode` refuses an origin path deeper than `MAX_PATH_COMPONENTS` (10).**
  `decode_explicit_path` had always refused `count > 10` with `PathTooDeep`,
  but `encode_path` wrote the count unchecked — so the encoder minted a
  well-formed card that its own decoder refused. A **write-only card**:
  engraved in metal, unrecoverable, produced at exit 0. In a batch it was
  invisible, because the other records mint fine and the run still exits 0
  with a full-looking bundle.

  **The Go port already had this check** (`seedhammer` `mk/encode.go`
  `encodePath`), so the primary was wrong and the downstream port was right —
  this Rust fix is a convergence *onto* the port, the opposite of the usual
  direction.

- **`mk encode --from-md1` refuses a key that is not a cosigner of a KEYED
  policy.** Stamping a card asserts "this xpub is intended to serve the policy
  with this stub" (SPEC §5). Minting that claim for a key the policy does not
  contain produced a card that looks correct, engraves fine, and is refused at
  recovery — with the cosigner set already parsed in-process. Keyless templates
  are unaffected: they carry no keys, so membership is not decidable from them
  and every template-form card stays legal.

- **Piping batch output into a consumer that closes early no longer panics.**
  Rust sets `SIGPIPE` to `SIG_IGN` before `main`, so `println!` into a closed
  pipe returned `Err` and panicked — `mk encode --keys big.txt | head` gave a
  Rust panic and exit 101 after a partial bundle. Now exits 141 silently, like
  every other Unix filter. Measured before/after: exit 101 + 194 stderr bytes →
  exit 141 + 0.

### Added

- **Each card in `--json` output names its own origin** (`origin_fingerprint`,
  `origin_path`), in both the single-card and batch forms. Without it the batch
  handed back N interchangeable blocks whose only link to the input records was
  position, forcing any consumer captioning plates to assume card order still
  matches file order — the assumption this project already has an incident for
  (30 plates captioned with the wrong cosigner). Consumers can now join on
  identity instead of counting. Additive; existing keys unchanged.

### Fixed — tests that passed while the behaviour they name was broken

- `json_batch_wraps_the_single_card_object` checked only `cards[0]`, so a
  mutant swapping `cards[1]`/`cards[2]` passed all 132 tests in the crate. Now
  checks every index, and asserts each card names its own record.
- `verify_from_keyless_template_md1_matches_template_id_stub` never compared
  against the golden stub — it tested self-agreement plus difference from one
  unrelated literal. Two independent corruptions of the identity logic survived
  it while killing its siblings. Now anchored to `EXPECTED_TEMPLATE_STUB`.
- The keyed-policy fixtures minted cards for an xpub that is **not** a cosigner
  of the fixture policy — the very defect the membership check now refuses.
  Switched to a real member; the stub does not depend on which cosigner is
  carded, so the assertions are unchanged.

### Changed — docs

- `docs/MK_CODEC_RUST_API.md` cited `md_codec::compute_policy_id_stub`, which
  **has never existed** (0 occurrences in md-codec's source), and described the
  stub with a formula wrong under every rule this project has shipped. The
  example did not compile. Replaced with the real form-aware dispatch.
- `bip/bip-mnemonic-key.mediawiki` contradicted itself on the exact rule F-128
  fixed: its glossary and "Policy ID stubs" section stated the unconditional
  WalletPolicyId while its own "Linkage to MD" section was already form-aware.
  An implementer reading only the first two would have built a silently wrong
  implementation — in the document furthest along toward external publication.
  All three sections now agree.


### Fixed

- **`mk encode --from-md1` / `mk verify --from-md1` can read a CHUNKED md1 at
  all (F-127).** Two defects, stacked. The vendored `md-codec` was **0.34.0**,
  five wire versions behind, so every chunk was refused with
  `wire-format version mismatch: got 9, expected 4`; bumped to **0.42.0**. With
  that fixed the error only *changed*, to
  `chunk set incomplete: got 1 chunks, expected 4`, because each `--from-md1`
  value was decoded INDEPENDENTLY — a four-chunk card was four incomplete sets.
  Values are now grouped by the 20-bit chunk-set id in their wire header, and
  each GROUP yields one stub.

  Scale, measured: a keyed wallet policy is 246 data symbols against a
  single-string cap of 80, so **every** keyed wallet-policy card is chunked.
  This was not a large-wallet edge case — `--from-md1` was unusable for all of
  them, and only ever worked on keyless templates short enough to fit one
  string.

  `--from-md1` still means one card per POLICY: grouping keys on the set id,
  not on adjacency, so a key card belonging to two wallets still gets two stubs
  in first-appearance order.

### Added

- **`mk encode --keys <FILE>`** — mint one card per key record instead of one
  card per invocation (F-223). Records are BIP-380 origin notation, one per
  line (`[fingerprint/path]xpub`); blank lines and `#` comments are ignored,
  and `-` reads stdin. Every card receives the same
  `--policy-id-stub`/`--from-md1` binding.

  Measured on an 11-cosigner wallet: **11 invocations → 1**, with output
  byte-identical to the loop it replaces.

  The record format was chosen over three parallel repeatable flags because
  parallel lists can desync, and a desync does not fail — it mints a card
  naming the wrong master.

  `--keys` is mutually exclusive with `--xpub`, `--origin-path`,
  `--origin-fingerprint`, `--chunk-set-id` and `--privacy-preserving`: each
  record carries its own origin, so a global one would have to override it or
  be ignored. Privacy-preserving cards are minted one at a time, deliberately —
  a record always declares a fingerprint, and dropping it silently is how a
  card gets engraved wrong.

  Plain output separates cards with a blank line (single-card output is
  unchanged — no leading or trailing blank). `--json` gains a `cards` array
  whose entries are exactly the object the single-card form emits.

  **`mk gui-schema` is byte-identical** — verified by diffing against a build of
  the previous tree. `--keys` is deliberately excluded from the GUI contract:
  the schema describes the form `mnemonic-gui` renders, that form mints ONE
  card, and `mnemonic-gui`'s mirror is hand-written with no automated gate
  against this repo.

### Changed — docs

- **`SPEC_mk_v0_1.md` §3.3 and §5 now state the FORM-AWARE stub rule (F-128)**:
  `WalletPolicyId` for a keyed wallet policy, `WalletDescriptorTemplateId` for a
  keyless template. The spec had named `WalletPolicyId` unconditionally while
  shipped `mk` has always dispatched on the form. §5's recovery flow was the
  load-bearing half — followed literally it would reject **every** card minted
  from a template, presenting as "none of my cards belong to this wallet".

## [0.13.0] — 2026-08-19 — consumes mk-codec 0.5.0 (BREAKING: derived `chunk_set_id`)

### Added

- **`mk encode --chunk-set-id <HEX>`** — pin the 20-bit `chunk_set_id` instead
  of letting it be derived from the payload. Chunked output only; single-string
  encodings carry no such field. For vector regeneration and conformance
  fixtures — the derived default is already deterministic, so ordinary encoding
  never needs it.

### Changed — BREAKING (inherited from mk-codec 0.5.0)

- `chunk_set_id` is now **derived** from the payload
  (top 20 bits of `SHA-256(canonical_bytecode)`, MSB-first) rather than drawn
  from the OS CSPRNG per call. Encoding the same card twice now reproduces the
  same strings; previously it did not, in violation of SPEC §2.5. See the
  `mk-codec` 0.5.0 entry for the full rationale.
- **Fixtures, goldens and transcripts holding a previously-random
  `chunk_set_id` must be regenerated.**

### Added — tests

- T4 external BIP-84/86 address and BIP-32 compact-form oracles.

## [0.12.1] — 2026-07-10 — SemVer-patch; consumes mk-codec 0.4.2 (docs + depth-0 vector; no wire/behavior change).

## [0.11.2] — 2026-06-23

**SemVer-PATCH — musl static-binary release asset + musl build/test CI leg. Ships the first fully-static, dependency-free `mk` Linux binaries (`x86_64-unknown-linux-musl` + `aarch64-unknown-linux-musl`) as GitHub-release tarballs on the `mk-cli-v*` tag, each with a per-arch `SHA256SUMS.<arch>` for offline / air-gapped verification. Also adds a musl compile/test CI leg to `ci.yml` (a separate `musl-check` job) and a dedicated `musl-binaries.yml` workflow triggered ONLY on `mk-cli-v*` (NOT the `mk-codec-v*` codec tag, so a pure codec tag does not build a CLI binary). `mk-codec` UNTOUCHED. No crate source / API / CLI-flag / subcommand change. NOT published to crates.io (binary-asset-only PATCH; the tag ships the binary). The shipped guarantee is *static + checksummed*, not bit-for-bit reproducible.**

### Added

- **musl static-binary release-asset workflow** (`.github/workflows/musl-binaries.yml`, NEW — standalone, fires ONLY on `mk-cli-v*`). Builds `mk` for `x86_64-unknown-linux-musl` (natively with `musl-tools` + `CC_x86_64_unknown_linux_musl=musl-gcc`) and `aarch64-unknown-linux-musl` (via `cross`), tarballs each as `mk-<version>-<arch>-linux-musl.tar.gz`, emits a per-arch `SHA256SUMS.<arch>`, and attaches them to the `mk-cli-v*` release via `gh release upload --clobber` (alongside the `mk-man.tar.gz` the existing `ci.yml` release-on-tag job attaches). Standalone (not folded into `ci.yml`) because `ci.yml` also fires on the `mk-codec-v*` codec tag, which must NOT build a CLI binary. `crt-static` left at its musl default (ON); `-Ctarget-feature=-crt-static` never set (per `rust#135244`). Toolchain pinned `@1.85.0`. The only C dep is the vendored libsecp256k1 in `secp256k1-sys`.
- **musl compile/test CI leg** (`.github/workflows/ci.yml`, new `musl-check` job). `cargo test -p mk-cli --target x86_64-unknown-linux-musl` (native, `musl-tools` + `CC_*=musl-gcc`) + `cross build` for aarch64-musl (build-only). Pinned `@1.85.0` (constellation parity).

## [0.11.1] — 2026-06-23

**SemVer-PATCH — BSD secret-hygiene parity + FreeBSD compile-gate. `set_non_dumpable()` (in `crates/mk-cli/src/process_hardening.rs`) was fenced `#[cfg(target_os = "linux")]` and a silent no-op on the BSDs, so an `mk` process on FreeBSD/OpenBSD/NetBSD could be ptrace/ktrace-introspected and could drop a core file a secret (passed inline on argv/heap) spills into. A second cfg arm restores parity. No new CLI flag / subcommand / output-shape. Linux behavior unchanged (the new arm is cfg-gated off everywhere but the BSDs). `mk-codec` UNTOUCHED. Shipped in lockstep with `mnemonic-toolkit` 0.73.1 / `md-cli` 0.11.1 / `ms-cli` 0.13.1 (byte-identical executable arm in all four CLI crates).**

### Changed

- **`set_non_dumpable()` gains a BSD parity arm** (`crates/mk-cli/src/process_hardening.rs`). Keeps the Linux `prctl(PR_SET_DUMPABLE, 0)` arm; adds a `#[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]` arm that does (i) on FreeBSD only, `procctl(P_PID, 0, PROC_TRACE_CTL, PROC_TRACE_CTL_DISABLE)` (disables ptrace/ktrace introspection AND core dumping) and (ii) on all three BSDs, `setrlimit(RLIMIT_CORE, {0, 0})` (hard-zeros the core-dump size). Best-effort (return values ignored). macOS/Windows remain a documented no-op. No `libc` version bump. Compile-gated BSD unit tests added (compile-checked but never executed by the chosen CI).
- **FreeBSD compile-gate added to CI** (`.github/workflows/ci.yml`, new `freebsd-compile-gate` job). Runs a WHOLE-CRATE `cargo check --target x86_64-unknown-freebsd -p mk-cli` (NOT `--lib` — mk-cli is bin-only and its `process_hardening` lives in the bin target; a `--lib` check would be silent false-green). Compile-covers the BSD hardening arm.

## [0.11.0] — 2026-06-23

**SemVer-MINOR — new `mk gen-man` subcommand (man-page self-emission). No wire/format change; `mk-codec` untouched.**

- **`mk gen-man --out <DIR>`** generates roff man pages for the whole `mk`
  CLI tree (`mk.1` + one `mk-<sub>.1` per subcommand) into `<DIR>`,
  creating it if absent. Pages are clap-generated via
  `clap_mangen::generate_to(Cli::command(), &dir)` — the bare, naive call
  with NO pre-`.build()` — so they are binary-faithful by construction and
  carry zero `*-help*.1` shadow pages. Part of the constellation-wide
  man-page rollout (`mnemonic`/`md`/`ms`/`mk` all gain `gen-man`).
- New dependency `clap_mangen = "0.3"` (requires clap `^4.0`; no clap bump —
  already on 4.6.1).
- `install.sh` drops these into the user manpath post-install
  (`~/.local/share/man/man1`), and the `mk-cli-v*` tag attaches an
  `mk-man.tar.gz` release asset.

## [0.10.2] — 2026-06-22

**SemVer-PATCH — help-text correction only. No flag, no API, no wire/behavior change; `mk-codec` untouched.**

- **`mk vectors --pretty` help text corrected.** The clap doc-comment on `--pretty`
  (`src/cmd/vectors.rs`) previously claimed it was "Ignored when `--out` is supplied".
  That was wrong: `write_per_fixture_files` honors `--pretty`, pretty-printing each
  per-fixture file written under `--out`. The help text now states `--pretty` applies
  to the per-fixture files as well. Behavior is unchanged (the code was already correct);
  this fixes the documented contract. A new `vectors_pretty_out_writes_indented_files`
  test pins it. Closes FOLLOWUP `mk-vectors-pretty-out-help-mismatch`.

## [0.10.1] — 2026-06-21

**SemVer-PATCH — two bug fixes in `mk` output hygiene (constellation bug-hunt cycle-12). No new flags, no wire/format change, `mk-codec` untouched.**

- **M12 — `mk repair` no longer emits invalid mixed-case `mk1` for all-uppercase input.** `reconstruct_corrected` (`src/cmd/repair.rs`) previously spliced the input's uppercase `MK1` prefix with lowercase bech32 data, producing a mixed-case string that `mk decode` rejects (`Error::MixedCase`, exit 2). The prefix is now lowercased so the emitted string is uniformly all-lowercase (codec canonical) and re-decodes to the same xpub. Lowercase input is unaffected (idempotent).
- **L20 — `classify_code_variant` off-by-one corrected.** A 96-symbol data-part (total length 99) was mislabeled `"regular"` when the authoritative `bch_code_for_length` (mk-codec) puts the "long" band at 96..=108. The threshold is now `93 + "mk1".len()` (data-part ≤ 93 ⇒ regular; ≥ 96 ⇒ long). Affects the display-only `code_variant`/`chunk_variants` fields of `mk decode`/`encode`/`inspect`; no funds/wire impact.

## [0.10.0] — 2026-06-19

**SemVer-MINOR — `policy_id_stub` derivation is now FORM-AWARE: a keyless template md1 binds on `WalletDescriptorTemplateId`, a keyed wallet-policy md1 on `WalletPolicyId`. Aligns `mk --from-md1` with `mnemonic-toolkit` #28 (`bundle --md1-form=template`).**

`mk encode --from-md1` and `mk verify --from-md1` previously derived the 4-byte
stub from `md_codec::compute_wallet_policy_id` **unconditionally**. For a
**keyless template** md1 (`!is_wallet_policy()` — e.g. a single-sig template
bundle, or any plain `pkh`/`wsh(...)` template with no `Pubkeys` TLV) that
computed the WRONG identity. `derive_stub_from_md1` now discriminates on
`md_codec::Descriptor::is_wallet_policy()`, mirroring the toolkit's
`bundle_binding_stub` (toolkit #28):

- **keyless template** (`!is_wallet_policy()`) → top 4 bytes of
  `md_codec::compute_wallet_descriptor_template_id` (md SPEC §8.1, key-stable
  BIP-388 template identity);
- **keyed wallet-policy** (`is_wallet_policy()`) → top 4 bytes of
  `md_codec::compute_wallet_policy_id` (md SPEC v0.13 §5.3 — the pre-#28 path,
  unchanged).

So a stub minted via `mk --from-md1` from a toolkit-emitted **template** bundle
now agrees byte-for-byte with the stub the toolkit stamped on the same card.

**Behavior change:** a stub previously stamped via `--from-md1` from a *keyless
template* md1 no longer matches (it now resolves to the template-id, not the
policy-id) — hence MINOR. Keyed wallet-policy md1s are unaffected.

No `mk-codec` change and **no `md-codec` pin bump** — both
`compute_wallet_descriptor_template_id` and `is_wallet_policy()` are public and
re-exported at the pinned `md-codec-v0.34.0`, and all stub goldens are
byte-stable across `md-codec` 0.34.0 → 0.37.0.

### Changed

- `crates/mk-cli/src/cmd/mod.rs`: `derive_stub_from_md1` gains the
  `!is_wallet_policy()` → `compute_wallet_descriptor_template_id` branch (form
  dispatch); rustdoc updated.
- `crates/mk-codec/src/key_card.rs`: `KeyCard::policy_id_stubs` field rustdoc
  corrected — the stub is no longer "always the WalletPolicyId" but the
  form-aware canonical identity.

### Added

- `crates/mk-cli/tests/template_id_stub.rs`: form-aware cells — keyless template
  `mk encode`/`mk verify` use the template-id stub (RED before the fix), and a
  keyed wallet-policy md1 still uses the policy-id stub (regression). Goldens
  are frozen INDEPENDENT literals (audit-I1 discipline).
- `crates/mk-cli/tests/round_trip.rs`: `from_md1_derivation` golden updated to
  the template-id stub (`PKH_BASIC_MD1` is a keyless `pkh` template).

## [0.9.0] — 2026-06-15

**SemVer-MINOR — standardized mstring display-grouping; `mk encode` text output is now space/5 print-once (was unbroken — corrective alignment with the other CLIs). Part of the cross-constellation `display-grouping-render-strip-v1` cycle (P3).**

### Added

- **`mk encode --group-size <u16>`** (default `5`, `0` = unbroken) + **`--separator <space|hyphen|comma>`** (keyword or literal `" "|-|,`, default `space`) — insert a separator every N characters in each emitted mk1 string. SPEC §3/§5. The default `mk encode` text output is now **space/5, single line, print-once** (previously UNBROKEN — a corrective default-output change bringing `mk` into line with `ms`/`md`), hence MINOR. `--json` ALWAYS carries the canonical **unbroken** string(s).
- **Separator-stripping intake on all six mk1-intake subcommands** (`decode`/`inspect`/`verify`/`repair`/`derive`/`address`) via the shared `read_mk1_strings`, on both the positional and `-`→stdin paths: a grouped or unbroken card both re-ingest. Strips ALL whitespace + `-` + `,` (SPEC §3.2) — previously `read_mk1_strings` only `.trim()`med edge whitespace, so interior separators were rejected. (mk-codec's decode tolerates no separators; this is a pure CLI-layer normalization.)
- Conformance vectors `design/display-grouping-vectors.tsv` (byte-identical copy of the toolkit canonical) + `.sha256`, CI-pinned (`sha256sum -c` in the fmt job) + a bin-crate driver test over every row.

### Notes

stdout text was never a declared-stable interface and `--json` is unaffected. **`mk-codec` is UNCHANGED** (the pure fns `render_grouped`/`strip_display_separators`/`is_display_separator`/`parse_separator` are mk-cli-local — mk-cli is bin-only; the conformance test is a bin-crate `#[cfg(test)]`). The `mk-codec` dep pin stays `0.4.0`. Cross-repo lockstep (toolkit collapse + manuals; `mnemonic-gui` schema-mirror flags + separator dropdown) lands in later phases; FOLLOWUP `display-grouping-render-strip-v1`.

## [0.8.0] — 2026-06-10

**SemVer-MINOR — `policy_id_stub` derivation aligned to the constellation's `WalletPolicyId`.** `mk encode --from-md1` and `mk verify --from-md1` now derive the 4-byte Policy ID stub from `md_codec::compute_wallet_policy_id(descriptor)` (md SPEC v0.13 §5.3 — the canonical-*expanded*, encoding-stable policy identity) instead of the md1 bytecode hash `SHA-256(canonical_bytecode)`. This matches `mnemonic-toolkit`'s `synthesize.rs` stub formula byte-for-byte, so a stub minted via `mk --from-md1` now agrees with toolkit-emitted bundle cards **and** survives a re-encode of the same logical wallet (origin/use-site elision, override-vs-baseline path placement) — which the bytecode hash did not. **Behavior change:** a stub a user previously stamped via the OLD `--from-md1` no longer matches. The bytecode-hash formula predated md-codec v0.13's WalletPolicyId and was stale; SPEC §3.3/§5/§9 + the BIP draft are updated in lockstep. No `mk-codec` change and no `md-codec` pin bump (`compute_wallet_policy_id` is present and byte-stable at the pinned `md-codec-v0.34.0`). Resolves `audit-2026-06-10-backlog` items `stub-formula-divergence` (I1) + `from-md1-test-tautology` (I2).

## [0.7.0] — 2026-05-30

**SemVer-MINOR — SLIP-0132 typed-prefix acceptance (A2).** (Backfilled entry — release commit `ac76f2d`; predated this file's coverage.) Resolved a tracked FOLLOWUP.

## [0.6.1] — 2026-05-30

**SemVer-PATCH — test-only.** (Backfilled entry — release commit `1748bd8`.) Added inert-subcommand negative-test cells (Phase 2). No CLI surface change.

## [0.6.0] — 2026-05-30

**SemVer-MINOR — two new read-only public-derivation subcommands: `mk address` + `mk derive`.** No private keys, no signing (an xpub has none); read-only by construction.

- **`mk address`** — render N receive/change addresses controlled by a card's xpub. The address type is inferred from the origin-path purpose **at canonical single-sig account depth** (`m/44'`→p2pkh, `49'`→p2sh-p2wpkh, `84'`→p2wpkh, `86'`→p2tr) and is overridable with `--address-type`; a card whose origin is **not** at account depth requires the explicit flag (and emits a stderr advisory that addresses are derived relative to the card's xpub). Multisig-cosigner cards (`m/48'`/`m/87'`) are **refused** (single-key addresses would not match the wallet). `--count N` (default 10) / `--range A,B`; `--chain receive|change|both`; `--network` override that must agree with the xpub's network kind (distinguishes signet/regtest); `--json`.
- **`mk derive`** — derive a child xpub at a relative **unhardened** path (`--path m/0/5`, or `--index N` sugar for `m/0/N`); hardened components are rejected (an xpub cannot derive them). Multisig cards are allowed (per-cosigner child derivation is legitimate). The emitted `child_xpub` is composable back through `mk encode`. `--json`.
- New shared `cmd::derive_support` module (`AddressType`/`CliNetwork` value enums, account-depth-gated `infer_address_type`, `render_address` under a `verification_only()` secp). No `mk-codec` change. `mk gui-schema` auto-reflects the new surface (value-enum dropdowns); paired `mnemonic-gui` schema-mirror + manual (`44-mk-cli.md`) + install-pin updates land in lockstep.

## [0.5.0] — 2026-05-30

**SemVer-MINOR — adopt `mk-codec 0.4.0` (mk1 no-path / depth-0 support).** A WIF / non-HD key now round-trips as an mk1 card carrying an empty wire path (no derivation path applies, so none is encoded); the decoder accepts a consistent depth-0 card. `mk-codec 0.4.0` also added the encode-time `XpubOriginPathMismatch` guard (rejects any card whose `xpub.depth`/`child_number` disagree with `origin_path`). (Backfilled changelog entry — the 0.5.0 release predated this file's coverage.)

## [0.4.2] — 2026-05-23

**SemVer-PATCH — process argv-hardening (`PR_SET_DUMPABLE`).** `mk` now calls `prctl(PR_SET_DUMPABLE, 0)` at the top of `main()` (Linux; no-op elsewhere), making `/proc/$PID/` unreadable to OTHER non-root UIDs and disabling core dumps — so a secret passed inline on argv can no longer be harvested by another user via `/proc/$PID/cmdline` or a core file. Residual same-UID window documented + accepted. New `process_hardening` module + `libc` dep. Part of the m-format constellation argv-hardening rollout (mnemonic-toolkit v0.34.7 + md-cli v0.6.1 + ms-cli v0.4.1). Tracked via the toolkit's `argv-overwrite-after-parse` FOLLOWUP closure.

## [0.4.1] — 2026-05-17

Patch release closing `from-md1-derivation-wire-version-skew` (filed
during v0.22.x follow-ups cycle Phase A.1' execution). Standalone
patch — no sibling lockstep.

### Changed

- `crates/mk-cli/Cargo.toml`: `md-codec` dep `=0.32.1` → `=0.34.0` (two
  minor-version jump; stale pin from before the v0.18+ wire-format
  release cycle).
- `crates/mk-cli/tests/round_trip.rs`: `PKH_BASIC_MD1` const refreshed
  from pre-v0.18 wire-format `md1qqpqqxyepwspuepy268e` to v0.34.0
  canonical `md1yqpqqxzq2qwfv8urt848e` (byte-exact with md-codec
  v0.34.0's `tests/vectors/pkh_basic.phrase.txt`).

### Fixed

- `from_md1_derivation` integration cell (`tests/round_trip.rs:45`)
  previously failed `WireVersionMismatch { got: 0 }` against any
  md-codec ≥ v0.18 — the fixture had not been refreshed since v0.17.
  Now passes against md-codec v0.34.0.

### Resolved (FOLLOWUPS)

- `from-md1-derivation-wire-version-skew` — fixture refresh + dep
  bump documented above.

## [0.3.1] — 2026-05-12

### Fixed

- `mk --version` and `mk --help` now exit `0` instead of `64`. The
  v0.3.0 `fn main()` mapped every `Cli::try_parse()` `Err` to
  `ExitCode::from(64)`, but clap returns `Err` for two non-error
  terminations as well — `ErrorKind::DisplayVersion` (`--version`)
  and `ErrorKind::DisplayHelp` (`--help`). The output already
  prints to stdout in those cases; the canonical Unix convention
  is exit 0. The fix branches on `e.kind()` and returns
  `ExitCode::SUCCESS` for the two display variants, preserving the
  catch-all 64 for real parse errors.
  Discovered during `bg002h/mnemonic-gui` v0.2.0 release prep
  (companion: `bg002h/mnemonic-gui`).
- New regression file `tests/version_help_exit_codes.rs` with
  three cells: `version_flag_exits_zero_and_prints_version`,
  `help_flag_exits_zero_and_prints_help`, and
  `unknown_flag_exits_64` (the negative-case backstop).
- `tests/gui_schema.rs` — replaced eight
  `s["name"] == Value::from("...")` patterns inside `.find()`
  closures with the equivalent `s["name"] == "..."`. The
  `clippy::cmp_owned` lint flagged the `Value::from` allocations
  as unnecessary; the v0.3.0 tag-push CI run failed all 9
  build-matrix jobs on this. The fix is mechanical (clippy's own
  suggestion) and unrelated to the exit-code surface, but is
  folded into this patch to make the v0.3.1 tag CI run actually
  green.
- `cargo fmt` applied to `src/main.rs`, `src/cmd/gui_schema.rs`,
  and `tests/gui_schema.rs` — additional pre-existing formatting
  drift that v0.3.0's tag CI flagged via the `Rustfmt` step. The
  formatter's own output; same release-hygiene rationale as the
  clippy fold above.

## [0.3.0] — 2026-05-12

Adds the `mk gui-schema` subcommand for consumption by `mnemonic-gui`'s
schema-mirror gate. Realizes Section C.2 of the `mnemonic-gui` v0.2 plan
(per the cross-repo `mnemonic-gui-schema-mirror` FOLLOWUPS entry).

### Added

- `mk gui-schema` — zero-argument subcommand that prints a machine-readable
  JSON description of the CLI's clap-derive flag surface. The JSON contract
  is the SPEC §7 shape shared across all four sibling CLIs (`md`, `ms`, `mk`,
  `mnemonic`):
  ```json
  {
    "version": 1,
    "cli": "mk",
    "subcommands": [
      { "name": "encode",
        "flags": [ { "name": "--xpub", "required": true, "kind": "text", "choices": null }, ... ],
        "positionals": [] },
      ...
    ]
  }
  ```
  `kind` is one of `"text"` / `"boolean"` / `"number"` / `"dropdown"` /
  `"path"`; complex types map to `"text"`. `choices` is non-null only for
  `"dropdown"`. The `gui-schema` and `help` subcommands are excluded from
  the emitted list.
- `crates/mk-cli/tests/gui_schema.rs` — 7 integration tests pinning the
  envelope shape, required-flag detection, and kind classification.

### Notes

- Wire format, decoder, encoder, vectors-corpus: **byte-identical** to
  `mk-cli` v0.2.0. This release adds a reflective subcommand only; no
  existing subcommand surface, flag, or behavior changes.
- Schema-mirror gate consumers (e.g., `mnemonic-gui`) may now invoke
  `mk gui-schema` instead of regex-extracting tokens from `mk <sub> --help`.
- Cross-repo lockstep: companion entries in `mnemonic-gui/FOLLOWUPS.md` and
  parallel `gui-schema` PRs landing in `descriptor-mnemonic` (md-cli) and
  `mnemonic-secret` (ms-cli) on the same cycle.

## [0.2.0] — 2026-05-08

Initial standalone `mk-cli` release. Provides the `mk` binary with
`encode`, `decode`, `inspect`, `verify`, and `vectors` subcommands.
See the manual chapter `mnemonic-toolkit/docs/manual/src/40-cli-reference/44-mk-cli.md`
for the canonical user-facing flag surface.
