#!/usr/bin/env bash
# RED/GREEN rows for design/FIX_mk_fe_keyed_policy.md (bughunt-1119 F-E: bh-mk-I2,
# bh-mk-I15, sweep-1122 row 15 mk-keys-contradictory-records).
#
# What it does: builds `mk` (cargo build --locked -p mk-cli, the repo's pinned
# 1.85 toolchain, no --release), writes six public md1 fixture policies and
# the key files below under $WORK, runs every CLI row the document prints and
# checks it against the MODE's expectation:
#   (red   = the base commit; see the note on red mode below)
#   green = the fixed behaviour (each refusal exits 64 -- since the exit-code spec 1 for an origin
#           that contradicts its policy, 2 for the rest -- with the exact section-2
#           text on stderr and nothing on stdout; controls unchanged)
# Rows: 27. Any row that does not match its expectation fails the script (exit 1).
#
# Exact-text rows: a MUST/ERRMUST starting with "=" compares the WHOLE stream to
# the rest (plus a newline; "=" alone means empty).
#
# What it does NOT cover: the nextest-only rows (crates/mk-cli/tests/bh1119_keyed_policy.rs:
# the --in - stdin row and the three I15 plant-proven tests);
# the I15 plants themselves; fmt, clippy, the full suite, the toolkit manual;
# non-Linux CI legs.
#
# Usage: scripts/mk-fe-keyed-policy-rows.sh green   (run from the repo root)
# The wallet tie (mk1 version 1) changed the flags and texts these rows print, so
# red mode is gone: to see red, run the copy of this script at the FIX's base.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
MODE=${1:?usage: $0 green}
case "$MODE" in green) ;; *) echo "usage: $0 green" >&2; exit 2;; esac
REPO=$(git rev-parse --show-toplevel)
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$REPO/target}
WORK=${WORK:-$REPO/target/mk-fe-rows}
case "$WORK$CARGO_TARGET_DIR" in /tmp*) echo "refusing /tmp" >&2; exit 2;; esac
cargo --version | grep -q '^cargo 1\.85\.' || { echo "cargo is not the 1.85 pin: $(cargo --version)" >&2; exit 2; }
(cd "$REPO" && cargo build --locked -q -p mk-cli)
MK="$CARGO_TARGET_DIR/debug/mk"
mkdir -p "$WORK"
cd "$WORK"

# Keys (public only). X0, X1, X2 = keys_batch.rs KEYS[0..3] xpubs.
X0=xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf
X1=xpub6DzhyrnFFYQ1HimDiM388xHnDiRPNdZJFBmmxge3Y1WWcHLtMJLfRuhRHqnQCPbTj3fGKTuKFLHzzwpJkp5Dtc3UtLKZKaVZe1yqMBXd6Vk
X2=xpub6EGx8sPr9FxPPE1rbZazhqWwpMXA3Hf5DYKtZbL7c4BSddzmQktp96UaTvecEkoCZysuaj79GMCFZYT1KKk7Ph2M3Kf5g8B82KZ8TZ9SKQR
# TV1M: BIP-32 test vector 1 master (fp 3442193e); LEAFM: generator point, zero chain code, depth 0.
TV1M=xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8
LEAFM=xpub661MyMwAqRbcEYS8w7XLSVeEsBXy79zSzH1J8vCdxAZningWLdN3zgtU6QzvJsNBNF5QPBBBg1yVF2LKrcfGdJq86PeLWDMUCYatZPzQu8R
# Policies: wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*)), shared origin m/48'/0'/0'/2'.
# A (tie 7d0c6b00): @0 = [73c5da0a]X0, @1 = [aabbccdd]X1 (from_md1_set.rs KEYED_POLICY_A).
cat > a.md1 <<'EOF'
md1ps5ss3qqypfdsssj5qqcyxppgtcgu79mg9d2h0xd6dw9yqqqqqq9m5rru59sg8ujjpvj8vjsdd
md1ps5ss3q9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs6806lhaes9lww0utxdwn8q
md1ps5ss3qtapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jnqqqqqqyevrqndn6jp35lg09y
md1ps5ss3qd9rllcf36szwcer8h73mk4csl2yu529qqleaqk0gwfmsrmrwqjfp9q79j4slhxp3rhg
md1ps5ss3qj3vzpkjnmfvwrkyx47dy9h67qjg38enum27e2ttzcw4e9lwxqfytcxvah29jql
EOF
# SPARSE : only @0 keyed ([73c5da0a]X0); @1 has no key (md 0.20.7 `md encode ... --key @0=X0
# --fingerprint @0=73c5da0a --path m/48'/0'/0'/2' --force-chunked`).
cat > sparse.md1 <<'EOF'
md1p68djqsqypfdsssj5qqcyxppgtgfeutks2x4zjqqqqqq9m5rru59s2sux6pn27t70435j
md1p68djqsy80aw2q4wgdpapgfl4pkhsdyytkwl5z8lphut2hvvpp5wl4lvu0q0yqds9shmz
md1p68djqstmn058ndxfl63kufyfsjwlt2vkk2nlqmlvch5n4shwf72glx5mwfv9dt3n7
EOF
# REP : A with @1's key replaced by X0 (md_codec 0.42 reassemble, edit, split;
# `md encode` refuses this shape, md-codec 0.42 decodes it).
cat > rep.md1 <<'EOF'
md1pmv6h3qqypfdsssj5qqcyxppgtcgu79mg9d2h0xd6dw9yqqqqqq9m5rru59sgg7ag4a0x0dncd
md1pmv6h3q9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs6806lhaes2ap5mdk8w3sjq
md1pmv6h3qtapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jnqqqqqq9m5rq6jhqw3ytxqe68
md1pmv6h3qd72zc9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs680cmwqvfsh39q3rg
md1pmv6h3q30m7umapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jjqhzyx8v4jp8gu2
EOF
# NOFP: A with no fingerprint TLV (same strings as `md encode` with --key @0=X0 --key @1=X1, no --fingerprint).
cat > nofp.md1 <<'EOF'
md1pe8rfqcqypfdsssj5qqcyxppf4c5sqqqqqqhwsv0jskp2rsal4egz4ep5859p875x67psyknkujqgmzf0q
md1pe8rfqcxgghvalgy07r0ck4wcczrgalt7lhxlg0x6vnl4rdcjgnpya7k5edv487ph7e3gs7jv7st75lfdv
md1pe8rfqct5n4shwf72vqqqqqqn9svfgll7zvw5qnkxgeal5wa4wy86389z3gq870g9n6rs9wen273zstzps
md1pe8rfqcd8wq0vdczfyy55tqsd5576trsa3p40nfpd7hsyjyf7vlx6hk2j6ckr4wf0m3sqgg75yh0kdx8qh
EOF
# ELIDED (tie 7d0c6b00): the same policy as A with the origin elided on the wire (md 0.20.7 `md encode
# 'wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))' --key @0=X0 --key @1=X1 --fingerprint @0=73c5da0a --fingerprint
# @1=aabbccdd`, no --path; --network signet with the tpub spellings prints the same strings).
cat > elided.md1 <<'EOF'
md1pagutqcqyppqqxppsg2z7z883w6pt24menwnt3fqqqqqqpwaqcl9pvz58pmltjs9tjrg0g2qcceg2p05qfnk7
md1pagutqcx0agd4urfpzanhaq3lcdlz64mrqgdrha0m7umapumfj075dhzfzvynh66n94j5lcygtrceackcw3eu
md1pagutqc2lmx9ayav9mj0jnqqqqqqyevrz28llsnr4qya3jx00arhdt3p75feg52qpln6pv7sk37vu86f7kq6r
md1pagutqcvunhq8kxupyjz229sgx620d93cwcs6he5skltczfzylx0ndtm9fdvtp6hyhacc2xv6gnptd9gvh
EOF
# SIGNET (tie 7d0c6b00): the same command plus --path "m/48'/1'/0'/2'" (inline-origin route).
cat > signet.md1 <<'EOF'
md1pnj4spqqypfds3cf2qqvzrqs59uyw0za5zk4thnxaxhzjqqqqqqza6p372zcq7v4ge62985c0w
md1pnj4spqx58pmltjs9tjrg0g2z0agd4urfpzanhaq3lcdlz64mrqgdrha0m7uctpms54h0enwgz
md1pnj4spqf7s7d5e8l2xm3y3xzfmadfj6e20ur0anz7jwkzae8efsqqqqqzvkpsdrzezreyu7f3n
md1pnj4spqvj3lluycagp8vv3nmlgam2ug04zw29zsq0u7st858yacpa3hqfysjsg8lv68gkr8ys3
md1pnj4spq3gkpqmffa5k8pmzr2lxjzma0qfygnue7d40v4943v82ujlhrqa7d2e323nl8qq
EOF
# X0D0: X0's chain code and key re-serialized at depth 0 (parent fp 00000000, child 0).
X0D0=xpub661MyMwAqRbcGQnC8zMGwRc4EXYJCgXrxx9kXtw1RXqu4TcW26PxHqssgp6sU4N5CR5o9QcUZPG31fzPeUHEVPkFit1WpVZTmqZLzpvZG2s
P0="48'/0'/0'/2'"
printf '[73c5da0a/%s]%s\n[73c5da0a/%s]%s\n' "$P0" "$X0" "$P0" "$X0" > twice.txt
printf '[73c5da0a/%s]%s\n# same record, h spelling\n[73c5da0a/48h/0h/0h/2h]%s\n' "$P0" "$X0" "$X0" > twice_h.txt
printf "[73c5da0a/%s]%s\n[73c5da0a/48'/0'/1'/2']%s\n[73c5da0a/%s]%s\n" "$P0" "$X0" "$X1" "$P0" "$X0" > rep13.txt
printf "[73c5da0a/%s]%s\n[73c5da0a/48'/0'/1'/2']%s\n" "$P0" "$X0" "$X0" > twoorigins.txt
printf '[73c5da0a/%s]%s\n\n[73c5da0a/%s]%s\n' "$P0" "$X0" "$P0" "$X1" > twokeys.txt
printf '[3442193e/]%s\n[3442193e/]%s\n' "$TV1M" "$LEAFM" > twomasters.txt
printf "[73c5da0a/48'/0'/9'/2']%s\n" "$X0" > batch9.txt
printf "[73c5da0a/%s]%s\n[73c5da0a/48'/0'/1'/2']%s\n[73c5da0a/48'/0'/2'/2']%s\n" "$P0" "$X0" "$X1" "$X2" > distinct.txt
printf '[73c5da0a/%s]%s\n[aabbccdd/%s]%s\n' "$P0" "$X0" "$P0" "$X1" > cosigners.txt

FAIL=0
cmpx() { if [ -z "$1" ]; then [ ! -s "$2" ]; else [ "$(cat "$2"; echo x)" = "$1"$'\n'x ]; fi; }
# row NAME EXPECTED_RC STDOUT_MUST STDOUT_MUST_NOT STDERR_MUST -- ARGS...   ("-" = no check)
row() {
  local name=$1 want=$2 must=$3 mustnot=$4 errmust=$5; shift 6
  local rc=0 f=${name//\//_}
  "$MK" "$@" >"$f.out" 2>"$f.err" || rc=$?
  local ok=1
  [ "$rc" = "$want" ] || ok=0
  if [ "${must:0:1}" = "=" ]; then cmpx "${must:1}" "$f.out" || ok=0
  else [ "$must" = - ] || grep -qF -- "$must" "$f.out" || ok=0; fi
  [ "$mustnot" = - ] || ! grep -qF -- "$mustnot" "$f.out" || ok=0
  if [ "${errmust:0:1}" = "=" ]; then cmpx "${errmust:1}" "$f.err" || ok=0
  else [ "$errmust" = - ] || grep -qF -- "$errmust" "$f.err" || ok=0; fi
  if [ $ok = 1 ]; then echo "OK   $MODE $name rc=$rc"; else
    echo "FAIL $MODE $name rc=$rc (want $want)"; sed 's/^/  out: /' "$f.out"; sed 's/^/  err: /' "$f.err"; FAIL=1; fi
}
# Section 2 texts (T-PATH, T-PATH-STD, T-FP, T-REPKEY, T-REC, T-KEY2, T-ORIGIN2, T-NOKEY).
tpath() { printf '%s' "xpub $1 is @$2 of the wallet policy with wallet tie $3, whose origin path for it is $4; the card declares $5. A card whose origin contradicts its own policy is refused; no card was minted."; }
tpathstd() { printf '%s' "xpub $1 is @$2 of the wallet policy with wallet tie $3, which states no origin path for it, so its policy id uses the standard origin path for its template, $4; the card declares $5. A card whose origin contradicts its own policy is refused; no card was minted. If $5 is this key's origin, re-encode the md1 with the keys' real origins (md encode --path, or the origin in the template) and mint against the new md1."; }
tfp() { printf '%s' "xpub $1 is @$2 of the wallet policy with wallet tie $3, whose master fingerprint for it is $4; the card declares $5. A card whose origin contradicts its own policy is refused; no card was minted."; }
trepkey() { printf '%s' "the wallet policy with wallet tie $1 holds xpub $2 at $3; BIP 388 requires the keys of a policy to be pairwise distinct, so the policy is refused and no card was minted."; }
trec() { printf '%s' "$1:$2: this record repeats line $3; a key is carded once, so a repeated record is refused and no card was minted."; }
tkey2() { printf '%s' "$1:$2: this record's key is also on line $3, with origin $4; one key has one origin, so the two records contradict each other and no card was minted."; }
torigin2() { printf '%s' "$1:$2: this record's origin $3 is also on line $4, with a different key; one origin derives one key (BIP 32), so the two records contradict each other and no card was minted."; }
tnokey() { printf '%s' "the policy card holds no key for @$1, so the wallet has no name yet: it needs every key. Give the policy card with all keys, or make a card that names no wallet with --untied"; }
M9="m/48'/0'/9'/2'"; M0="m/$P0"; M1="m/48'/0'/1'/2'"
row fe_i2_path_contradicts_policy 1 = - "=error: $(tpath "$X0" 0 7d0c6b00 "$M0" "$M9")" -- encode --xpub "$X0" --origin-path "$M9" --origin-fingerprint 73c5da0a --from-md1-set a.md1
row fe_i2_path_contradicts_policy_json 1 "={\"error\":{\"details\":null,\"exit_code\":1,\"kind\":\"Mismatch\",\"message\":\"$(tpath "$X0" 0 7d0c6b00 "$M0" "$M9")\"},\"schema_version\":1}" - = -- encode --xpub "$X0" --origin-path "$M9" --origin-fingerprint 73c5da0a --from-md1-set a.md1 --json
row fe_i2_fingerprint_contradicts_policy 1 = - "=error: $(tfp "$X0" 0 7d0c6b00 73c5da0a deadbeef)" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint deadbeef --from-md1-set a.md1
row fe_i2_second_slot_contradicts_policy 1 = - "=error: $(tpath "$X1" 1 7d0c6b00 "$M0" "$M1")" -- encode --xpub "$X1" --origin-path "$M1" --origin-fingerprint 73c5da0a --from-md1-set a.md1
row fe_i2_sparse_policy_is_refused_for_its_missing_key 2 = - "=error: $(tnokey 1)" -- encode --xpub "$X0" --origin-path "$M9" --origin-fingerprint 73c5da0a --from-md1-set sparse.md1
row fe_i2_batch_record_contradicts_policy 1 = - "=error: $(tpath "$X0" 0 7d0c6b00 "$M0" "$M9")" -- encode --keys batch9.txt --from-md1-set a.md1
row fe_i2_policy_repeats_key 2 = - "=error: $(trepkey 9235431a "$X0" "@0, @1")" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --from-md1-set rep.md1
row fe_i2_elided_origin_path_contradicts_policy 1 = - "=error: $(tpathstd "$X0" 0 7d0c6b00 "$M0" "$M9")" -- encode --xpub "$X0" --origin-path "$M9" --origin-fingerprint 73c5da0a --from-md1-set elided.md1
row fe_i2_elided_origin_signet_card 1 = - "=error: $(tpathstd "$X0" 0 7d0c6b00 "$M0" "m/48'/1'/0'/2'")" -- encode --xpub "$X0" --origin-path "m/48'/1'/0'/2'" --origin-fingerprint 73c5da0a --from-md1-set elided.md1
row fe_i2_elided_origin_master_card 1 = - "=error: $(tpathstd "$X0D0" 0 7d0c6b00 "$M0" m)" -- encode --xpub "$X0D0" --origin-path "m" --privacy-preserving --from-md1-set elided.md1
row fe_keys_identical_record_twice 2 = - "=error: $(trec "--keys file" 2 1)" -- encode --keys twice.txt --tie deadbeef
row fe_keys_identical_record_h_spelling 2 = - "=error: $(trec "--keys file" 3 1)" -- encode --keys twice_h.txt --tie deadbeef
row fe_keys_identical_record_non_adjacent 2 = - "=error: $(trec "--keys file" 3 1)" -- encode --keys rep13.txt --tie deadbeef
row fe_keys_one_key_two_origins 2 = - "=error: $(tkey2 "--keys file" 2 1 "[73c5da0a/$P0]")" -- encode --keys twoorigins.txt --tie deadbeef
row fe_keys_one_origin_two_keys 2 = - "=error: $(torigin2 "--keys file" 3 "[73c5da0a/$P0]" 1)" -- encode --keys twokeys.txt --tie deadbeef
row fe_keys_one_origin_two_masters 2 = - "=error: $(torigin2 "--keys file" 2 "[3442193e/]" 1)" -- encode --keys twomasters.txt --tie deadbeef
# Controls. The exit-code spec changed some of their codes:
# (2026-11-26) moved after this FIX: a non-member 64 -> 1, an unreadable md1 1 -> 2.
NONMEMBER_RC=1
row fe_control_true_origin_mints 0 mk1 - "1 of them carded here, 1 not carded" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --from-md1-set a.md1
row fe_control_privacy_preserving_mints 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M0" --privacy-preserving --from-md1-set a.md1
row fe_control_policy_without_fingerprints_mints 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint deadbeef --from-md1-set nofp.md1
row fe_control_sparse_policy_is_refused_for_every_key 2 = - "=error: $(tnokey 1)" -- encode --xpub "$X1" --origin-path "$M1" --origin-fingerprint 73c5da0a --from-md1-set sparse.md1
row fe_control_complete_policy_nonmember_refused "$NONMEMBER_RC" = - "is not a cosigner of the wallet policy with wallet tie 7d0c6b00" -- encode --xpub "$X2" --origin-path "m/48'/0'/2'/2'" --origin-fingerprint 73c5da0a --from-md1-set a.md1
row fe_control_distinct_records_mint 0 mk1 - "card 3 of 3" -- encode --keys distinct.txt --tie deadbeef
row fe_control_both_cosigners_mint 0 mk1 - "card 2 of 2" -- encode --keys cosigners.txt --from-md1-set a.md1
row fe_control_two_distinct_ties_mint 0 mk1 - "the card names wallets 7d0c6b00, deadbeef" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --tie deadbeef --from-md1-set a.md1
row fe_tie_from_two_sources_is_one_tie 0 mk1 - "the card names wallet 7d0c6b00" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --from-md1-set a.md1 --tie 7d0c6b00 --from-md1-set a.md1
row fe_control_md_default_elided_origin_mints 0 mk1 - "wallet 7d0c6b00 has 2 cosigner(s); 1 of them carded here, 1 not carded" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --from-md1-set elided.md1
# X0 is an xpub at a coin-type-1 path: since the network rule it needs the flag
ACCEPT=--accept-coin-type-mismatch
row fe_control_signet_card_against_path_md1_mints 0 mk1 - "wallet 7d0c6b00 has 2 cosigner(s); 1 of them carded here, 1 not carded" -- encode --xpub "$X0" --origin-path "m/48'/1'/0'/2'" --origin-fingerprint 73c5da0a --from-md1-set signet.md1 ${ACCEPT:+"$ACCEPT"}
[ $FAIL = 0 ] && echo "ALL ROWS MATCH $MODE" || { echo "ROWS DIFFER FROM $MODE"; exit 1; }
