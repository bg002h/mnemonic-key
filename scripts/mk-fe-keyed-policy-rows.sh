#!/usr/bin/env bash
# RED/GREEN rows for design/FIX_mk_fe_keyed_policy.md (bughunt-1119 F-E: bh-mk-I2,
# bh-mk-I15, sweep-1122 row 15 mk-keys-contradictory-records, mk-dup-stub).
#
# What it does: builds `mk` (cargo build --locked -p mk-cli, the repo's pinned
# 1.85 toolchain, no --release), writes six public md1 fixture policies and
# the key files below under $WORK, runs every CLI row the document prints and
# checks it against the MODE's expectation:
#   red   = the base commit's behaviour (each defect mints at exit 0; controls pass)
#   green = the fixed behaviour (each refusal exits 64 -- since the exit-code spec 1 for an origin
#           that contradicts its policy, 2 for the rest -- with the exact section-2
#           text on stderr and nothing on stdout; controls unchanged)
# Rows: 32 (red and green). Any row that does not match its expectation fails the script (exit 1).
#
# Exact-text rows: a MUST/ERRMUST starting with "=" compares the WHOLE stream to
# the rest (plus a newline; "=" alone means empty).
#
# What it does NOT cover: the nextest-only rows (crates/mk-cli/tests/bh1119_keyed_policy.rs:
# the --in - stdin row and the three I15 plant-proven tests);
# the I15 plants themselves; fmt, clippy, the full suite, the toolkit manual;
# non-Linux CI legs.
#
# Usage: scripts/mk-fe-keyed-policy-rows.sh red|green   (run from the repo root)
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
MODE=${1:?usage: $0 red|green}
case "$MODE" in red|green) ;; *) echo "usage: $0 red|green" >&2; exit 2;; esac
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
# A (stub 38bd7cec): @0 = [73c5da0a]X0, @1 = [aabbccdd]X1 (from_md1_set.rs KEYED_POLICY_A).
cat > a.md1 <<'EOF'
md1phfqjscqypfdsssj5qqcyxppgtcgu79mg9d2h0xd69wpyhwsv0jskp2rsal4egz4ep5859tgszz6nfrmxxu
md1phfqjscyyl6smtcxjz9m806prlsm794tkxqs6806lhaeh6reknylagmwyjycf8044xtt9f2sh8s2qmluz9k
md1phfqjsct7ph7e30f8tpwunu5uevrz28llsnr4qya3jx00arhdt3p75feg52qpln6pv7sunxm82xcuvzwz77
md1phfqjscwuq7cmsyjgffgkpqmffa5k8pmzr2lxjzma0qfygnue7d40v4943v82ujlhrqtpecdsed8lzy4
EOF
# SPARSE (stub 3a7f6520): only @0 keyed ([73c5da0a]X0); @1 has no key (md 0.20.7 `md encode ... --key @0=X0
# --fingerprint @0=73c5da0a --path m/48'/0'/0'/2' --force-chunked`).
cat > sparse.md1 <<'EOF'
md1phfdfqsqypfdsssj5qqcyxppgtgfeutks2z4qjhwsv0jskp2rsalste8t7q4ug6lc9
md1phfdfqsxu5p2us6r6zsnl2rd0q6gghvalgy07r0ck4wcczrgalt7cflapwe20dhlce
md1phfdfqstmn058ndxfl63kufyfsjwlt2vkk2nlqmlvch5n4shwf72gmypvsn5w37vsc
EOF
# REP (stub 58e73a11): A with @1's key replaced by X0 (md_codec 0.42 reassemble, edit, split;
# `md encode` refuses this shape, md-codec 0.42 decodes it).
cat > rep.md1 <<'EOF'
md1pjf3yscqypfdsssj5qqcyxppgtcgu79mg9d2h0xd69wpyhwsv0jskp2rsal4egz4ep5859ltqm5w2mhpf5l
md1pjf3yscyyl6smtcxjz9m806prlsm794tkxqs6806lhaeh6reknylagmwyjycf8044xtt9f7n87x7eftxdh4
md1pjf3ysct7ph7e30f8tpwunu5am5rru59s2su80aw2q4wgdpapgfl4pkhsdyytkwl5z8lphr0gtu3d9mhg39
md1pjf3ysc03d2a3syx3m7halwd7s7d5e8l2xm3y3xzfmadfj6e20ur0anz7jwkzae8efq3cyt5er0q2ntw
EOF
# NOFP: A with no fingerprint TLV (same strings as `md encode` with --key @0=X0 --key @1=X1, no --fingerprint).
cat > nofp.md1 <<'EOF'
md1p4t77qcqypfdsssj5qqcyxppg4cyja6p372zc9gwrh7h9q2hyxs7s5yl6smtcxjz9su3jc7dpjyfg7r
md1p4t77qcxem7sgluxl3d2a3syx3m7halwd7s7d5e8l2xm3y3xzfmadfj6e20ur0anzstahr692d657ch
md1p4t77qct5n4shwf72wvkp39rllcf36szwcer8h73mk4csl2yu529qqleaqk0gwfmsq7pad9tzzelh8x
md1p4t77qcv7cmsyjgffgkpqmffa5k8pmzr2lxjzma0qfygnue7d40v4943v82ujlhrqqmsugupwwlp376
EOF
# ELIDED (stub 38bd7cec): the same policy as A with the origin elided on the wire (md 0.20.7 `md encode
# 'wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))' --key @0=X0 --key @1=X1 --fingerprint @0=73c5da0a --fingerprint
# @1=aabbccdd`, no --path; --network signet with the tpub spellings prints the same strings).
cat > elided.md1 <<'EOF'
md1p6exgqcqyppqqxppsg2z7z883w6pt24menw3tsf9m5rru59s2su80aw2q4wgdpapgfl4qfc9rz7fun3ljt
md1p6exgqcymtcxjz9m806prlsm794tkxqs6806lhaeh6reknylagmwyjycf8044xtt9flsgykya2c8r5dns9
md1p6exgqc2lmx9ayav9mj0jnn9svfgll7zvw5qnkxgeal5wa4wy86389z3gq870g9n6rjwcwymn7ze269dn3
md1p6exgqcwq0vdczfyy55tqsd5576trsa3p40nfpd7hsyjyf7vlx6hk2j6ckr4wf0m3sxfhltklhr5l70
EOF
# SIGNET (stub 00912ee3): the same command plus --path "m/48'/1'/0'/2'" (inline-origin route).
cat > signet.md1 <<'EOF'
md1p7jevscqypfds3cf2qqvzrqs59uyw0za5zk4thnxazhqjthgx8egtq4pcwl6u5p2us6r6z60rmh08edqknh
md1p7jevscxz0agd4urfpzanhaq3lcdlz64mrqgdrha0m7umapumfj075dhzfzvynh66n94j5vwgzhytysyvy6
md1p7jevsctlqmlvch5n4shwf72wvkp39rllcf36szwcer8h73mk4csl2yu529qqleaqk0gwf9h02c9vwzk8s5
md1p7jevsc0wq0vdczfyy55tqsd5576trsa3p40nfpd7hsyjyf7vlx6hk2j6ckr4wf0m3swujkjv9r7y8ge
EOF
# X0D0: X0's chain code and key re-serialized at depth 0 (parent fp 00000000, child 0).
X0D0=xpub661MyMwAqRbcGQnC8zMGwRc4EXYJCgXrxx9kXtw1RXqu4TcW26PxHqssgp6sU4N5CR5o9QcUZPG31fzPeUHEVPkFit1WpVZTmqZLzpvZG2s
TPL=md1pqqgqpssfl2l33x0yhyr7   # keyless template wpkh, stub 559e64b2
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
# Section 2 texts (T-PATH, T-PATH-STD, T-FP, T-REPKEY, T-REC, T-KEY2, T-ORIGIN2, T-STUB).
tpath() { printf '%s' "xpub $1 is @$2 of the wallet policy with stub $3, whose origin path for it is $4; the card declares $5. A card whose origin contradicts its own policy is refused; no card was minted."; }
tpathstd() { printf '%s' "xpub $1 is @$2 of the wallet policy with stub $3, which states no origin path for it, so its policy id uses the standard origin path for its template, $4; the card declares $5. A card whose origin contradicts its own policy is refused; no card was minted. If $5 is this key's origin, re-encode the md1 with the keys' real origins (md encode --path, or the origin in the template) and mint against the new md1."; }
tfp() { printf '%s' "xpub $1 is @$2 of the wallet policy with stub $3, whose master fingerprint for it is $4; the card declares $5. A card whose origin contradicts its own policy is refused; no card was minted."; }
trepkey() { printf '%s' "the wallet policy with stub $1 holds xpub $2 at $3; BIP 388 requires the keys of a policy to be pairwise distinct, so the policy is refused and no card was minted."; }
trec() { printf '%s' "$1:$2: this record repeats line $3; a key is carded once, so a repeated record is refused and no card was minted."; }
tkey2() { printf '%s' "$1:$2: this record's key is also on line $3, with origin $4; one key has one origin, so the two records contradict each other and no card was minted."; }
torigin2() { printf '%s' "$1:$2: this record's origin $3 is also on line $4, with a different key; one origin derives one key (BIP 32), so the two records contradict each other and no card was minted."; }
tstub() { printf '%s' "policy stub $1 is bound twice; a card lists each policy once, so a stub repeated across --policy-id-stub, --from-md1 and --from-md1-set is refused and no card was minted."; }
M9="m/48'/0'/9'/2'"; M0="m/$P0"; M1="m/48'/0'/1'/2'"
if [ "$MODE" = red ]; then
  row fe_i2_path_contradicts_policy 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M9" --origin-fingerprint 73c5da0a --from-md1-set a.md1
  row fe_i2_path_contradicts_policy_json 0 '"mk1_strings"' - - -- encode --xpub "$X0" --origin-path "$M9" --origin-fingerprint 73c5da0a --from-md1-set a.md1 --json
  row fe_i2_fingerprint_contradicts_policy 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint deadbeef --from-md1-set a.md1
  row fe_i2_second_slot_contradicts_policy 0 mk1 - - -- encode --xpub "$X1" --origin-path "$M1" --origin-fingerprint 73c5da0a --from-md1-set a.md1
  row fe_i2_sparse_slot_contradicts_policy 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M9" --origin-fingerprint 73c5da0a --from-md1-set sparse.md1
  row fe_i2_batch_record_contradicts_policy 0 mk1 - - -- encode --keys batch9.txt --from-md1-set a.md1
  row fe_i2_policy_repeats_key 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --from-md1-set rep.md1
  row fe_i2_elided_origin_path_contradicts_policy 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M9" --origin-fingerprint 73c5da0a --from-md1-set elided.md1
  row fe_i2_elided_origin_signet_card 0 mk1 - - -- encode --xpub "$X0" --origin-path "m/48'/1'/0'/2'" --origin-fingerprint 73c5da0a --from-md1-set elided.md1
  row fe_i2_elided_origin_master_card 0 mk1 - - -- encode --xpub "$X0D0" --origin-path "m" --privacy-preserving --from-md1-set elided.md1
  row fe_keys_identical_record_twice 0 mk1 - "card 2 of 2" -- encode --keys twice.txt --policy-id-stub deadbeef
  row fe_keys_identical_record_h_spelling 0 mk1 - "card 2 of 2" -- encode --keys twice_h.txt --policy-id-stub deadbeef
  row fe_keys_identical_record_non_adjacent 0 mk1 - "card 3 of 3" -- encode --keys rep13.txt --policy-id-stub deadbeef
  row fe_keys_one_key_two_origins 0 mk1 - "card 2 of 2" -- encode --keys twoorigins.txt --policy-id-stub deadbeef
  row fe_keys_one_origin_two_keys 0 mk1 - "card 2 of 2" -- encode --keys twokeys.txt --policy-id-stub deadbeef
  row fe_keys_one_origin_two_masters 64 = - "does not match the xpub" -- encode --keys twomasters.txt --policy-id-stub deadbeef
  row fe_stub_repeated_policy_id_stub 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --policy-id-stub deadbeef --policy-id-stub deadbeef
  row fe_stub_repeated_non_adjacent 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --policy-id-stub deadbeef --policy-id-stub 11111111 --policy-id-stub deadbeef
  row fe_stub_repeated_non_adjacent_tail 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --policy-id-stub deadbeef --policy-id-stub 11111111 --policy-id-stub 11111111
  row fe_stub_repeated_from_md1 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --from-md1 "$TPL" --from-md1 "$TPL"
  row fe_stub_repeated_across_channels 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --policy-id-stub 559e64b2 --from-md1 "$TPL"
else
  row fe_i2_path_contradicts_policy 1 = - "=error: $(tpath "$X0" 0 38bd7cec "$M0" "$M9")" -- encode --xpub "$X0" --origin-path "$M9" --origin-fingerprint 73c5da0a --from-md1-set a.md1
  row fe_i2_path_contradicts_policy_json 1 "={\"error\":{\"details\":null,\"exit_code\":1,\"kind\":\"Mismatch\",\"message\":\"$(tpath "$X0" 0 38bd7cec "$M0" "$M9")\"},\"schema_version\":1}" - = -- encode --xpub "$X0" --origin-path "$M9" --origin-fingerprint 73c5da0a --from-md1-set a.md1 --json
  row fe_i2_fingerprint_contradicts_policy 1 = - "=error: $(tfp "$X0" 0 38bd7cec 73c5da0a deadbeef)" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint deadbeef --from-md1-set a.md1
  row fe_i2_second_slot_contradicts_policy 1 = - "=error: $(tpath "$X1" 1 38bd7cec "$M0" "$M1")" -- encode --xpub "$X1" --origin-path "$M1" --origin-fingerprint 73c5da0a --from-md1-set a.md1
  row fe_i2_sparse_slot_contradicts_policy 1 = - "=error: $(tpath "$X0" 0 3a7f6520 "$M0" "$M9")" -- encode --xpub "$X0" --origin-path "$M9" --origin-fingerprint 73c5da0a --from-md1-set sparse.md1
  row fe_i2_batch_record_contradicts_policy 1 = - "=error: $(tpath "$X0" 0 38bd7cec "$M0" "$M9")" -- encode --keys batch9.txt --from-md1-set a.md1
  row fe_i2_policy_repeats_key 2 = - "=error: $(trepkey 58e73a11 "$X0" "@0, @1")" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --from-md1-set rep.md1
  row fe_i2_elided_origin_path_contradicts_policy 1 = - "=error: $(tpathstd "$X0" 0 38bd7cec "$M0" "$M9")" -- encode --xpub "$X0" --origin-path "$M9" --origin-fingerprint 73c5da0a --from-md1-set elided.md1
  row fe_i2_elided_origin_signet_card 1 = - "=error: $(tpathstd "$X0" 0 38bd7cec "$M0" "m/48'/1'/0'/2'")" -- encode --xpub "$X0" --origin-path "m/48'/1'/0'/2'" --origin-fingerprint 73c5da0a --from-md1-set elided.md1
  row fe_i2_elided_origin_master_card 1 = - "=error: $(tpathstd "$X0D0" 0 38bd7cec "$M0" m)" -- encode --xpub "$X0D0" --origin-path "m" --privacy-preserving --from-md1-set elided.md1
  row fe_keys_identical_record_twice 2 = - "=error: $(trec "--keys file" 2 1)" -- encode --keys twice.txt --policy-id-stub deadbeef
  row fe_keys_identical_record_h_spelling 2 = - "=error: $(trec "--keys file" 3 1)" -- encode --keys twice_h.txt --policy-id-stub deadbeef
  row fe_keys_identical_record_non_adjacent 2 = - "=error: $(trec "--keys file" 3 1)" -- encode --keys rep13.txt --policy-id-stub deadbeef
  row fe_keys_one_key_two_origins 2 = - "=error: $(tkey2 "--keys file" 2 1 "[73c5da0a/$P0]")" -- encode --keys twoorigins.txt --policy-id-stub deadbeef
  row fe_keys_one_origin_two_keys 2 = - "=error: $(torigin2 "--keys file" 3 "[73c5da0a/$P0]" 1)" -- encode --keys twokeys.txt --policy-id-stub deadbeef
  row fe_keys_one_origin_two_masters 2 = - "=error: $(torigin2 "--keys file" 2 "[3442193e/]" 1)" -- encode --keys twomasters.txt --policy-id-stub deadbeef
  row fe_stub_repeated_policy_id_stub 2 = - "=error: $(tstub deadbeef)" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --policy-id-stub deadbeef --policy-id-stub deadbeef
  row fe_stub_repeated_non_adjacent 2 = - "=error: $(tstub deadbeef)" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --policy-id-stub deadbeef --policy-id-stub 11111111 --policy-id-stub deadbeef
  row fe_stub_repeated_non_adjacent_tail 2 = - "=error: $(tstub 11111111)" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --policy-id-stub deadbeef --policy-id-stub 11111111 --policy-id-stub 11111111
  row fe_stub_repeated_from_md1 2 = - "=error: $(tstub 559e64b2)" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --from-md1 "$TPL" --from-md1 "$TPL"
  row fe_stub_repeated_across_channels 2 = - "=error: $(tstub 559e64b2)" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --policy-id-stub 559e64b2 --from-md1 "$TPL"
fi
# Controls: identical in both modes, except two exit codes the exit-code spec
# (2026-11-26) moved after this FIX: a non-member 64 -> 1, an unreadable md1 1 -> 2.
NONMEMBER_RC=1; MD1_RC=2; [ "$MODE" = red ] && { NONMEMBER_RC=64; MD1_RC=1; }
row fe_control_true_origin_mints 0 mk1 - "1 of them carded here, 1 not carded" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --from-md1-set a.md1
row fe_control_privacy_preserving_mints 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M0" --privacy-preserving --from-md1-set a.md1
row fe_control_policy_without_fingerprints_mints 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint deadbeef --from-md1-set nofp.md1
row fe_control_sparse_unfilled_slot_mints 0 mk1 - - -- encode --xpub "$X1" --origin-path "$M1" --origin-fingerprint 73c5da0a --from-md1-set sparse.md1
row fe_control_complete_policy_nonmember_refused "$NONMEMBER_RC" = - "is not a cosigner of the wallet policy with stub 38bd7cec" -- encode --xpub "$X2" --origin-path "m/48'/0'/2'/2'" --origin-fingerprint 73c5da0a --from-md1-set a.md1
row fe_control_distinct_records_mint 0 mk1 - "card 3 of 3" -- encode --keys distinct.txt --policy-id-stub deadbeef
row fe_control_both_cosigners_mint 0 mk1 - "card 2 of 2" -- encode --keys cosigners.txt --from-md1-set a.md1
row fe_control_two_distinct_stubs_mint 0 mk1 - - -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --policy-id-stub deadbeef --from-md1 "$TPL"
row fe_control_chunk_set_given_twice_unchanged "$MD1_RC" = - "chunk set incomplete: got 8 chunks, expected 4" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --from-md1-set a.md1 --from-md1-set a.md1
row fe_control_md_default_elided_origin_mints 0 mk1 - "policy 38bd7cec has 2 cosigner(s); 1 of them carded here, 1 not carded" -- encode --xpub "$X0" --origin-path "$M0" --origin-fingerprint 73c5da0a --from-md1-set elided.md1
# X0 is an xpub at a coin-type-1 path: since the network rule it needs the flag
# (the base commit of red mode has no such flag).
ACCEPT=--accept-coin-type-mismatch; [ "$MODE" = red ] && ACCEPT=
row fe_control_signet_card_against_path_md1_mints 0 mk1 - "policy 00912ee3 has 2 cosigner(s); 1 of them carded here, 1 not carded" -- encode --xpub "$X0" --origin-path "m/48'/1'/0'/2'" --origin-fingerprint 73c5da0a --from-md1-set signet.md1 ${ACCEPT:+"$ACCEPT"}
[ $FAIL = 0 ] && echo "ALL ROWS MATCH $MODE" || { echo "ROWS DIFFER FROM $MODE"; exit 1; }
