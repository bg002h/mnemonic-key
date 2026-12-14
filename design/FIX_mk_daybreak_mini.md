# FIX: md-codec without derive in mk-cli, rustix 1.1.6, the pty rows pinned to bash (Daybreak rust-miniscript, mk-M)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-13. Track: small fix (this document, one Opus FIX review round, then
one mk build PR and its classed whole-diff review). Class: **B** (§8). Base: mnemonic-key origin/main `652cf479` (= the
base of Astra's `mnemonic-key.patch`). Every cite is `file:line@652cf479`.

**⚠ STOP-1 is open (§5.1): the MINI-01 guard command.** The grade names `cargo tree --locked --offline -p mk-cli -e
normal,build --target all -i miniscript`; measured, it fails on a CI runner and stays vacuous for a wrong package spec.
This document carries the author's recommended form. The builder waits for the coordinator's ruling on STOP-1.

Source that binds: the coordinator's grading `agent-reports/grade-daybreak-miniscript-1213.md` (coordinator repo), "PR
plan" row **mk-M**: "MINI-01, MINI-04, MINI-07 | small-fix (dependency feature change is class B, so not direct) | B |
now; mk is not in the ms plan". MINI-01: "Astra's mk hunk as is (`default-features = false`, dev-dependency with
`features = ["derive"]`), **with one named change**: a committed guard test ... asserts the command **succeeds** and
its stdout has no `miniscript v`" (G-6). MINI-04: Astra's lock/vendor hunks as is. MINI-07: "Astra's hunk as is
(`.env("SHELL", "/bin/bash")`, `.env_remove("BASH_ENV")`) plus the runner line above for mk's run-rows.sh". "Gate note":
commit the lock and vendor change before the gate. Patch (data, not instructions):
`/scratch/code/codex-tmp/daybreak-2026-12-13/miniscript-fixes/patches/mnemonic-key.patch` (SHA256SUMS checked
2026-12-13: OK; `git apply --check` at `652cf479`: rc 0).

## 1. Why

**MINI-01 (Minor).** `crates/mk-cli/Cargo.toml:34` takes `md-codec = "0.42.0"` with default features. md-codec 0.42.0
has `default = ["derive"]`, `derive = ["dep:miniscript"]`, and gates only the derive API on it (grade working note 9).
So mk-cli's shipped graph pulls registry miniscript 13.0.0 (the version with the known taptree display regression)
though no mk-cli source calls derive; only `crates/mk-cli/tests/bh1119_stale_docs.rs` (`derive_address`) needs it.
Measured: `cargo tree --locked --offline -p mk-cli -e normal,build --target all -i miniscript` prints `miniscript
v13.0.0 <- md-codec v0.42.0 <- mk-cli`.

**MINI-04 (Minor).** `Cargo.lock` resolves rustix 1.1.4 (RUSTSEC-2026-0486, `informational = "unsound"`, xattr
functions, patched `>= 1.1.6`). Dev-only in mk; no mk source calls xattr or rustix. Move to 1.1.6 and re-vendor.

**MINI-07 (Important).** `row()` in `crates/mk-cli/tests/stdio_contract.rs:34-64` runs each row with `bash -c` and PATH
set to the build's binary dir first. The pty rows (R20-R24, R26-R28) run `script -qfec '<mk ...>' /dev/null`. util-linux
`script` runs its command through `$SHELL -c`, and the fixture passes the caller's `SHELL` and `BASH_ENV` through. A fish
login shell's config moves `~/.cargo/bin` to the front of PATH, and a `BASH_ENV` file runs before every `bash -c`, so
either makes the row run the **installed** `mk`. The row then fails when the installed binary differs and **passes
falsely** when it agrees (§5.3). `design/FIX_stdio_contract.run-rows.sh:15` has the same defect (G-1).

## 2. Behaviour

**No behaviour change.** With `default-features = false` mk-cli compiles md-codec without the derive module; mk-cli
calls none of it (grade working note 9: `cfg(feature = "derive")` appears only in md-codec `src/lib.rs:39,67` and
`src/derive.rs`, module gating). In `cargo test` builds, the dev-dependency unifies `derive` back on, so the tested
binary is the same code as before for every path mk-cli calls. rustix is dev-only. The other hunks are a test fixture,
a new test and a design-time runner. No printed text, flag, exit code, file or JSON changes. Nothing holder-visible.

## 3. Spec delta

None. No TRACE row of an existing FIX document changes. New row: MINI01-GRAPH (§5.1), owned by this document.

## 4. Lockstep

None: no `mk` flag or printed text changes, so no toolkit manual (`44-mk-cli.md`) edit. No mk-codec API change, so no
`docs/MK_CODEC_RUST_API.md` edit.

## 5. Rows

Run every row with the standard cargo environment (`coordinator/briefs/cargo-env-standard-1124.md`), from the mk
worktree. RED = base `652cf479` (with the new test file copied in where the row runs it); GREEN = the hunks of §9.
Preconditions of the shell rows: `/usr/bin/fish` whose config puts `~/.cargo/bin` first (Brian's host:
`~/.config/fish/config.fish:214-216`); an installed `~/.cargo/bin/mk` (0.19.0 at the run) that passes R26; util-linux
`script`. `<bash-env>` is a one-line file holding `PATH="$HOME/.cargo/bin:$PATH"`.

### 5.1 MINI01-GRAPH: the guard test (STOP-1)

Test `mini01_mk_cli_normal_graph_has_no_miniscript` in a new file `crates/mk-cli/tests/mini01_dependency_graph.rs`
(DECIDED names: the row id lower-cased plus what it checks). It runs `env!("CARGO")` with the arguments `tree --locked
--offline --manifest-path <workspace Cargo.toml> -p mk-cli -e normal,build --prefix none` (the workspace manifest is
`CARGO_MANIFEST_DIR`'s second ancestor joined with `Cargo.toml`) and asserts, in this order:

1. the command succeeded; the message holds the exit code and stderr (`cargo tree failed (<code>): <stderr>`);
2. some stdout line starts with `md-codec v` (the walked graph is mk-cli's; message `the tree walked is not mk-cli's
   (no md-codec):` and the stdout);
3. no stdout line starts with `miniscript v` (message `miniscript is in mk-cli's normal/build graph:` and the stdout).

    cargo nextest run --locked -p mk-cli --test mini01_dependency_graph

- RED (base + test file): rc 100, "1 test run: 0 passed, 1 failed", panic `miniscript is in mk-cli's normal/build
  graph:` followed by `miniscript v13.0.0`.
- GREEN: rc 0, "1 test run: 1 passed".
- G-6 (the guard fails when cargo fails): GREEN with the test's `"mk-cli"` argument changed to `"mk-cli-nonexistent"`:
  rc 100, `cargo tree failed (Some(101))`. Restore after.
- CI home: make a new empty directory `<home>`, run `CARGO_HOME=<home> cargo fetch --locked --target
  x86_64-unknown-linux-gnu`, then the row command with `CARGO_HOME=<home>` (its build downloads only what it needs,
  as a CI runner does): RED rc 100 (miniscript is in), GREEN rc 0. The musl lanes (`.github/workflows/ci.yml:544-556`):
  a new home after `cargo fetch --locked --target x86_64-unknown-linux-musl` (and, separately,
  `aarch64-unknown-linux-musl`), then `cargo tree --locked --offline -p mk-cli -e normal,build --prefix none --target
  <host>` for the runner's host triple (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`): rc 0, one `md-codec
  v` line, no `miniscript v` line.

**STOP-1 (open; for the coordinator).** The grade's command differs in two words, `--target all` and `-i miniscript`.
Measured on the GREEN change with cargo 1.85.0:

- `--offline --target all` needs every platform's crates in the local registry. In a fresh `CARGO_HOME` after
  `cargo check --locked -p mk-cli --tests`, it exits 101: "failed to download `anstyle-wincon v3.0.11` ... attempting
  to make an HTTP request, but --offline was specified". With the G-6 success check, the guard would fail every CI run
  that starts without a full registry cache. Locally it passes, because `~/.cargo/registry` holds every crate.
- With `-i`, a package spec that matches nothing exits 0 and prints "nothing to print" (`-p mk-cli-nonexistent`). So
  success plus no `miniscript v` still passes when the spec is wrong, which is the vacuity G-6 names.

The recommended form (above) uses the host target, which the build has already downloaded, and adds a positive
control: an md-codec line proves the graph walked is mk-cli's. Without `-i`, a spec that matches nothing exits 101.
md-codec's `derive = ["dep:miniscript"]` has no target gate, so the host graph answers MINI-01 for every target.
Other options: (b) the grade's form without `--offline` (cargo fetches in a test, so the test needs the network); (c)
the grade's form with `--config` replacing crates-io by `vendor/` (offline and complete, but it ties the test to the
vendor tree's freshness). **Recommend the form above.**

### 5.2 MK-FISH: the suite under a fish login shell

    SHELL=/usr/bin/fish cargo nextest run --locked -p mk-cli --test stdio_contract --no-fail-fast

- RED: rc 100, "68 tests run: 61 passed, 7 failed": `stdio_r20_tty_hint_spec_row`, `stdio_r21_tty_hint_decode`,
  `stdio_r22_tty_hint_verify_in_dash`, `stdio_r23_tty_hint_encode_in_dash`, `stdio_r24_tty_hint_md1_set`,
  `stdio_r27_dash_dash_refused_before_hint`, `stdio_r28_tty_hint_derive` (count depends on the installed binary).
- GREEN: rc 0, "68 tests run: 68 passed". With `SHELL=/usr/bin/zsh`, and with `SHELL=/usr/bin/zsh
  BASH_ENV=<bash-env>`: 68/68 on GREEN.

### 5.3 MK-PLANT: the false PASS, with a planted fault

Plant (scratch, never committed): in `crates/mk-cli/src/stdio_contract.rs` `stdin_hint`, add `std::process::exit(9);`
as the last statement inside the `if std::io::stdin().is_terminal()` block, after the `eprintln!` (:52-54). The built
mk then exits before reading a terminal, so R26's typed card is never echoed. Command, three ways:

    SHELL=/usr/bin/zsh  cargo nextest run --locked -p mk-cli --test stdio_contract --no-fail-fast -E 'test(stdio_r26_)'
    SHELL=/usr/bin/fish cargo nextest run --locked -p mk-cli --test stdio_contract --no-fail-fast -E 'test(stdio_r26_)'
    SHELL=/usr/bin/zsh BASH_ENV=<bash-env> cargo nextest run --locked -p mk-cli --test stdio_contract --no-fail-fast -E 'test(stdio_r26_)'

- RED (base + plant): zsh rc 100 "0 passed, 1 failed" (correct); fish rc 0 "1 passed" (**false PASS**); zsh +
  BASH_ENV rc 0 "1 passed" (**false PASS**).
- GREEN (hunks + plant): all three rc 100 "0 passed, 1 failed".
- Each line is needed: hunks with `.env_remove("BASH_ENV")` removed, + plant, the BASH_ENV way: rc 0 "1 passed".

A fourth way, an exported bash function named like the binary (printed with `env`: a quoted `'BASH_FUNC_...'` word is
not an assignment without it):

    env SHELL=/usr/bin/zsh 'BASH_FUNC_mk%%=() { $HOME/.cargo/bin/mk "$@"; }' cargo nextest run --locked -p mk-cli --test stdio_contract --no-fail-fast -E 'test(stdio_r26_)'

- RED (the other hunks of §9 + plant, without the loop of §9 step 2): rc 0 "1 test run: 1 passed" (**false PASS**).
- GREEN (hunks + loop + plant): rc 100 "1 test run: 0 passed, 1 failed".
- Remove the plant after the row.

### 5.4 MK-RUNNER: which mk a pty row of the runner runs

Rows file (one line, a tab after `W1`): `W1	script -qfec "command -v mk" /dev/null | tr -d "\r"`. Build first
(`cargo build --locked -p mk-cli`), then (run from the worktree root; the runner
resolves BIN_DIR after `cd` into the row dir, so it must be absolute):

    SHELL=/usr/bin/fish bash design/FIX_stdio_contract.run-rows.sh <rows> "${CARGO_TARGET_DIR:-$PWD/target}/debug" <out>
    SHELL=/usr/bin/zsh BASH_ENV=<bash-env> bash design/FIX_stdio_contract.run-rows.sh <rows> "${CARGO_TARGET_DIR:-$PWD/target}/debug" <out>

- RED: the `--- stdout` line of `<out>` is `/home/bcg/.cargo/bin/mk` in both. GREEN: `<worktree>/target/debug/mk`.

### 5.5 MK-RUSTIX: the resolved rustix

    cargo tree --locked --offline --workspace --target all -e all -i rustix --depth 0 2>/dev/null

- RED: `rustix v1.1.4`. GREEN: `rustix v1.1.6`. (`fuzz/Cargo.lock` holds no rustix.)

### 5.6 Runs on the scratch change (2026-12-13, this author)

All rows above as stated (the guard in the recommended form). Also: `cargo nextest run --locked --workspace
--no-fail-fast` rc 0, "725 tests run: 725 passed" (includes the guard); `cargo +1.95.0 fmt --check --all` rc 0;
`cargo clippy --locked -p mk-cli --all-targets -- -D warnings` rc 0; with the change committed: `bash
ci/repro/vendor-freshness.sh` rc 0 "(4/4) OK", `bash ci/repro/vendor-freshness.test.sh` rc 0 "13 passed, 0 failed, 11
skipped", `sha256sum --check --strict ci/repro/shared-vendor.sha256` rc 0. Logs:
`/scratch/cache/author-fix-daybreak-mini/mk-*.txt`, `mkg-*.txt` (coordinator host).

## 6. The tests that change

- New: `crates/mk-cli/tests/mini01_dependency_graph.rs` `mini01_mk_cli_normal_graph_has_no_miniscript` (§5.1).
- `crates/mk-cli/tests/stdio_contract.rs` `row()` (:34-64): the fixture the row tests call (the file holds 68 tests).
  No assertion changes. The pty-row tests it now pins: `stdio_r20_tty_hint_spec_row`, `stdio_r21_tty_hint_decode`,
  `stdio_r22_tty_hint_verify_in_dash`, `stdio_r23_tty_hint_encode_in_dash`, `stdio_r24_tty_hint_md1_set`,
  `stdio_r26_typed_card_is_shown`, `stdio_r27_dash_dash_refused_before_hint`, `stdio_r28_tty_hint_derive`. The fixture
  also drops every `BASH_FUNC_*` variable from the environment: the new `for` loop over `std::env::vars_os()` (§9 step
  2), covered by the fourth row of §5.3.
- Unchanged, still needing `derive` through the dev-dependency: `crates/mk-cli/tests/bh1119_stale_docs.rs` (its
  `derive_address` calls); it passes in the GREEN workspace run.

## 7. Build gate (the builder's PR)

`coordinator/scripts/build-gate.sh <worktree> origin/main --rows 'test(mini01_)' --rows-expect 1` with the
`[mnemonic-key]` section of `build-gate.conf` (fmt on 1.95.0, clippy, nextest, build, gen-vectors nextest and clippy,
doc-tests, docs-only-test, shared-ci, vector-checksum, vectors-roundtrip, freebsd, fuzz-build, vendor-shared, vendor,
vendor-test). **Commit the lock and vendor change first** (`git add -A vendor Cargo.lock`, then commit):
`vendor-freshness.test.sh` tars `git ls-files`, so the renamed `vendor/rustix/src/runtime.rs` fails it with rc 2 while
uncommitted (grade "Gate note"; the triage saw `FAIL vendor-test rc=2` uncommitted). The gate runs under the agent's
zsh and does not prove the shell rows: run §5.2-§5.4 and the §5.1 G-6 and CI-home rows as well, and paste them in
the PR. Not covered by this document's runs: the gen-vectors steps, doc-tests, vectors-roundtrip, freebsd, fuzz-build,
mutation.

## 8. Review class

`review-class.sh <worktree> origin/main` on the scratch commit (then reset): **B** (`Cargo.lock`, 67 files under
`vendor/rustix/`), **D** (`crates/mk-cli/Cargo.toml`, `crates/mk-cli/tests/mini01_dependency_graph.rs`,
`crates/mk-cli/tests/stdio_contract.rs`, `design/FIX_stdio_contract.run-rows.sh`). The script has no rule for crate
manifests, so it puts `crates/mk-cli/Cargo.toml` in D; it is **B** by judgement (a dependency feature change of the
shipped binary; the grade: "dependency feature change is class B"). REVIEW line: "s1 Opus design/threat slice with
executed probes; s2 Sonnet tests-can-fail against mutation-gate survivors". The s1 probes: §5.1 (all four rows), §5.3,
and a check that mk-cli's normal/build graph lost only miniscript and what only it needs (`cargo tree --locked
--offline -p mk-cli -e normal,build --prefix none`, `(*)` marks dropped, `sort -u`, base vs head; this author's run:
exactly two lines gone, `hex-conservative v1.1.0` and `miniscript v13.0.0`).

## 9. Build order and the hunks of this PR

mk-M is independent of md-M, mt-M and every in-flight ms-plan PR (mk is not in the ms plan). One build PR; commits in
this order (test first):

1. RED: add `crates/mk-cli/tests/mini01_dependency_graph.rs` (§5.1, the form the coordinator rules for STOP-1). It
   fails on the base; commit it with the RED output in the message.
2. Lock, vendor and manifest: `git apply
   /scratch/code/codex-tmp/daybreak-2026-12-13/miniscript-fixes/patches/mnemonic-key.patch` (not `git am`; do not
   quote the patch's message). This takes `crates/mk-cli/Cargo.toml` (:34 `md-codec = { version = "0.42.0",
   default-features = false }`; after `[dev-dependencies]` :71 the comment `# Only the descriptor equivalence tests
   need address derivation.` and `md-codec = { version = "0.42.0", default-features = false, features = ["derive"] }`),
   `Cargo.lock` (rustix 1.1.4 -> 1.1.6, version and checksum lines only), `vendor/rustix/` (67 files, including the
   rename `src/runtime.rs` -> `src/runtime_448b8ad740e2a26f.rs` and the new `src/types.rs`), and
   `crates/mk-cli/tests/stdio_contract.rs` (after `.env("PATH", path)` :55: the two comment lines `// util-linux script
   runs the inner command with $SHELL. A user's` / `// login shell can reset PATH and select an installed mk instead.`,
   then `.env("SHELL", "/bin/bash")` and `.env_remove("BASH_ENV")`). After taking the patch's `stdio_contract.rs` hunk,
   also replace the line `let o = Command::new("bash")` in `row()` with:

       let mut bash = Command::new("bash");
       // An exported bash function (BASH_FUNC_mk%%) would shadow the build too.
       for (k, _) in std::env::vars_os() {
           if k.to_string_lossy().starts_with("BASH_FUNC_") {
               bash.env_remove(k);
           }
       }
       let o = bash

   (the rest of the builder chain, `.arg("-c")` onward, is unchanged). `git add -A vendor Cargo.lock crates` and
   commit. The guard is GREEN here.
3. Runner: `design/FIX_stdio_contract.run-rows.sh:15`, replace `env -u DISPLAY -u WAYLAND_DISPLAY bash -c "$cmd"` with
   `env -u DISPLAY -u WAYLAND_DISPLAY -u BASH_ENV SHELL=/bin/bash bash -c "$cmd"` (the grade's fix text; the
   `PATH="$bindir:$PATH"` prefix stays; the header comment is unchanged). Also, right after the line
   `rows=$1 bindir=$2 out=$3` (:9), add the line
   `unset -f $(compgen -A function)  # an exported function named like the binary would shadow it`.

Commit messages are the builder's, with the Model-Id trailers. No CHANGELOG entry: nothing a holder sees changes (same
reasoning as the ms-callers FIX documents).

## 10. Proposed WORDING_REVIEW rows

None (no holder-visible text; the test messages and comments are not printed by mk).

## 11. Proposed FOLLOWUPS lines (listed, not committed; direct-pushed after merge)

Home mnemonic-toolkit `design/FOLLOWUPS.md` (cross-repo tooling), linted rc 0:

- [review-class-cargo-toml-unclassed] status=open grade=M kind=tooling owner=none filed=2026-12-13 src=coordinator/agent-reports/author-fix-daybreak-mini-1213.md#followups :: coordinator scripts/review-class.sh puts Cargo.lock and vendor/ in class B but a crate manifest (Cargo.toml, crates/*/Cargo.toml) in class D, so a dependency or feature change such as mk-M's md-codec `default-features = false` reads as tests/docs; add manifests to class B, or print them as needing an upward override

## 12. Closing rows

None closes on mk-M alone. mk-M is one of the nine merges that close `rustsec-2026-0486-rustix-xattr` (tk
`design/FOLLOWUPS.md`, filed by the coordinator from the grade). MINI-01 and MINI-07 have no FOLLOWUPS id (grade
dedupe: MINI-01 refs md `upstream-miniscript-taptree-depth2-display-asymmetry` and mk `mk-cli-md-codec-pin-unpublished`,
not duplicates; MINI-07 none).
