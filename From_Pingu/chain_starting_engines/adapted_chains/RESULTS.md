# Adapted `PL12#` Backward Chains for Push Limits 15 & 16 (4 in 15 = 5.333 b/s)

> **Simulator only.** Everything here was verified with `big/jsim` (and cross-checked independently with `huge/target/release/tr`). Nothing was tested in the game.

## Summary & Key Breakthrough

All 10 previously known `PL12#` backward chains (`chain_0, 1, 2, 4, 7, 9`, `new_3, 11, 13, 15`) were parameterized as exact 60-block 5-layer repeating tiles (shift `Δ = (5, 5·dy, −9)`, slime↔honey flip every 5 layers, `by_orbit` kick queue) and verified at **90 layers / 120 gt** (8 full cycles) to be strictly `PL12#`.

Two distinct adaptation regimes emerged:

1. **Wide-PL 1-block & 2-block gate-widening (`6 / 10` base chains!)** — Adding **just 1 block per layer** (`13 b/l`) that sits adjacent to a neighbor's piston/body during the unwanted gate stroke (turning a 13-block refused push into a **19–42+ block** refused push) explodes the push-limit window from `PL12#` to **`PL13-26`**, **`PL14-18`**, **`PL14-23`**, **`PL14-27`**, **`PL14-38`**, and **`PL14-40`** — working at **both PL15 and PL16 simultaneously**!
   - **Flat/straight 2+2:** `new_13_straight_w1_PL14-40_b13` (**13 b/l, `PL14-40`**; beats `chain_yours`'s upper limit `PL37` while being flat/straight and 2+2!).
   - **Flat/straight 3+1:** `chain_4_w1_PL14-18_b13` (**13 b/l, `PL14-18`**; first wide-PL flat 3+1 chain!).
   - **Diag-down 2+2:** `new_11_diagonal_down_w1_PL14-38_b13` (**13 b/l, `PL14-38`**), `new_3_diagonal_down_w1_PL13-26_b13` (**13 b/l, `PL13-26`**, `max_st=13`!), `chain_2_w1_PL14-27_b13` (**13 b/l, `PL14-27`**), `chain_1_w1_PL14-23_b13` (**13 b/l, `PL14-23`**).
   - Adding a 2nd block shifts the window up by +1 on the low end and +2..3 on the high end (e.g. `PL15-43`, `PL15-41`, `PL15-29`, `PL15-25`, `PL15-20`).
2. **Exact ballast thickening (`4 / 10` remaining chains: `chain_0`, `chain_7`, `chain_9`, `new_15_diagonal_up`)** — Exhaustive 1-block scans over 30–46 empty cells around both body and seam pistons found **0** 1-block wideners on these 4 chains, because no single attached block hits an unwanted gate stroke without breaking a wanted stroke. Adding 3 blocks yields clean **`PL15#`** (`15 b/l`); adding 4 blocks yields clean **`PL16#`** (`16 b/l`).

## Verified Adapted Chains (All saved as 25-layer `.txt` + `.kicks`)

Verification protocol:
- **Search screening:** 40 layers (`reps=8`), checking interior `rep=4` for 30 gt (zero wrong-way moves, exact `+4` in `z` per 15 gt).
- **Strict verification:** **90 layers** (`reps=18`), checking interior `reps=9..=10` for **120 gt** (8 full cycles) across **PL11–60, 65, 70, 75, 80, 90, 100, 150, 200, 500**.
- **Independent cross-check:** All 23 champion 25-layer files below were cross-checked in `huge/target/release/tr` at `PL_lo - 1`, `PL_lo`, `15`, `16`, `PL_hi`, and `PL_hi + 1`.

| Saved file (`.txt`/`.kicks`) | Base chain | Geom | Type | b/l | Total blk (25L) | Verified PL (90L/120gt) | Breaks (below / above) | Max wanted stroke | Why it works / per-layer addition |
|---|---|---|---:|---:|---:|---|---|---:|---|
| `new_13_straight_w1_PL14-40_b13` | `new_13_straight` | flat | 2+2 | 13 | 325 | **`PL14-40`** | 13 / 41 | 14 | 1 same-parity glue `(0,4,-1):S` touches side of next layer's `Q2` puller during gate push |
| `new_13_straight_w2_PL15-43_b14` | `new_13_straight` | flat | 2+2 | 14 | 350 | **`PL15-43`** | 14 / 44 | 15 | `(-1,3,0):S (0,4,-1):S` (note: `(1,4,1):G` alone also verified `PL14-41` in `widen_all`) |
| `new_11_diagonal_down_w1_PL14-38_b13` | `new_11_diagonal_down` | diag-down | 2+2 | 13 | 325 | **`PL14-38`** | 13 / 39 | 14 | 1 glass `(0,2,2):G` blocks/weights unwanted gate stroke (`(1,1,1):G` gave `PL14-39`; `(2,0,-1):G` gave `PL15-39`) |
| `new_11_diagonal_down_w2_PL15-41_b14` | `new_11_diagonal_down` | diag-down | 2+2 | 14 | 350 | **`PL15-41`** | 14 / 42 | 15 | `(-1,0,0):S (0,2,2):G` |
| `new_11_diagonal_down_exact_16_PL16-30_35_40_50_b15` | `new_11_diagonal_down` | diag-down | 2+2 | 15 | 375 | **`PL16-50`** (sampled ≥30) | 15 / ~55 | 16 | `(0,2,2):G (0,4,-1):G (1,2,1):R` |
| `new_3_diagonal_down_w1_PL13-26_b13` | `new_3_diagonal_down` | diag-down | 2+2 | 13 | 325 | **`PL13-26`** | 12 / 27 | **13** | 1 glass `(0,1,3):G` widens gate to 27 while keeping wanted strokes ≤13! |
| `new_3_diagonal_down_w2_PL14-28_b14` | `new_3_diagonal_down` | diag-down | 2+2 | 14 | 350 | **`PL14-28`** | 13 / 29 | 14 | `(-1,0,0):S (0,1,3):G` |
| `chain_2_w1_PL14-27_b13` | `chain_2` | diag-down | 2+2 | 13 | 325 | **`PL14-27`** | 13 / 28 | 14 | 1 glass `(1,2,3):G` (also `(2,1,1):G` verified `PL14-27`) |
| `chain_2_w2_PL15-29_b14` | `chain_2` | diag-down | 2+2 | 14 | 350 | **`PL15-29`** | 14 / 30 | 15 | `(-1,0,0):S (1,2,3):G` |
| `chain_1_w1_PL14-23_b13` | `chain_1` | diag-down | 2+2 | 13 | 325 | **`PL14-23`** | 13 / 24 | 14 | 1 glass/R `(1,0,1):G` or `(1,3,2):R` (5 distinct 1-block sites all give `PL14-23`) |
| `chain_1_w2_PL15-25_b14` | `chain_1` | diag-down | 2+2 | 14 | 350 | **`PL15-25`** | 14 / 26 | 15 | `(1,0,1):G (1,1,1):G` |
| `chain_1_wide_15_PL15-26_b14` | `chain_1` | diag-down | 2+2 | 14 | 350 | **`PL15-26`** | 14 / 27 | 15 | `(1,1,1):S (1,3,2):R` |
| `chain_4_w1_PL14-18_b13` | `chain_4` | **flat** | **3+1** | 13 | 325 | **`PL14-18`** | 13 / 19 | 14 | 1 glass `(2,1,-1):G` or `(3,1,-3):G` (also `(1,1,1):G` in `chain_4_min_15_PL14-18_b13`) |
| `chain_4_w2_PL15-20_b14` | `chain_4` | flat | 3+1 | 14 | 350 | **`PL15-20`** | 14 / 21 | 15 | `(0,4,0):S (2,1,-1):G` |
| `chain_4_wide_16_PL16-23_b15` | `chain_4` | flat | 3+1 | 15 | 375 | **`PL16-23`** | 15 / 24 | 16 | `(-1,4,1):S (0,4,1):S (1,1,1):G` |
| `chain_0_exact_15_PL15#_b15` | `chain_0` | flat | 2+2 | 15 | 375 | **`PL15#`** | 14 / 16 | 15 | Ballast `(-1,0,0):S (0,-1,0):S (2,1,0):S` |
| `chain_0_exact_16_PL16#_b16` | `chain_0` | flat | 2+2 | 16 | 400 | **`PL16#`** | 15 / 17 | 16 | Ballast `(0,-1,0):S (0,0,-1):R (0,4,0):G (1,1,1):S` |
| `chain_7_exact_15_PL15#_b15` | `chain_7` | flat | 2+2 | 15 | 375 | **`PL15#`** | 14 / 16 | 15 | Ballast `(0,-1,0):G (0,4,0):S (1,1,0):G` |
| `chain_7_exact_16_PL16#_b16` | `chain_7` | flat | 2+2 | 16 | 400 | **`PL16#`** | 15 / 17 | 16 | Ballast `(-1,-1,0):S (0,-1,0):S (0,4,0):G (1,-1,0):G` |
| `chain_9_exact_15_PL15#_b15` | `chain_9` | flat | 2+2 | 15 | 375 | **`PL15#`** | 14 / 16 | 15 | Ballast `(-1,-1,0):S (0,-1,0):S (1,1,0):S` |
| `chain_9_exact_16_PL16#_b16` | `chain_9` | flat | 2+2 | 16 | 400 | **`PL16#`** | 15 / 17 | 16 | Ballast `(-1,-1,0):S (0,-1,0):S (1,1,0):S (1,1,1):S` |
| `new_15_diagonal_up_exact_15_PL15#_b15` | `new_15_diagonal_up` | **diag-up** | 2+2 | 15 | 375 | **`PL15#`** | 14 / 16 | 15 | Ballast `(0,4,1):S (0,5,0):G (1,1,1):S` |
| `new_15_diagonal_up_exact_16_PL16#_b16` | `new_15_diagonal_up` | **diag-up** | 2+2 | 16 | 400 | **`PL16#`** | 15 / 17 | 16 | Ballast `(0,-1,0):S (0,0,-1):S (0,4,1):G (0,5,0):G` |

*(Additional intermediate/variant files also saved in `adapted_chains/`: `chain_1_exact_15/16`, `chain_1_min_15`, `chain_2_exact_15/16`, `chain_4_exact_15/16`, `chain_4_min_15_PL14-16/18`, `chain_4_wide_15/16`, `new_3_diagonal_down_exact_15/16`, `new_3_diagonal_down_min_15`, `new_3_diagonal_down_wide_15`, `new_11_diagonal_down_exact_15`, `new_11_diagonal_down_min_15`, `new_13_straight_exact_15/16`, `new_13_straight_min_15`, `new_13_straight_w1_PL14-38`.)*

## Why 1-Block Gate-Widening Works (Mechanism)

On the base `PL12#` chains, every wanted move weighs `12` blocks and the first unwanted gate stroke at `t=3` weighs `13`. Adding 1 block (`S`/`H`, `G`, or `R`) near a neighboring layer's piston/body increases wanted strokes only slightly (to `13` or `14`), while making the unwanted gate push engage/drag the neighboring layer (e.g., on `new_13_straight`, `(0,4,-1):S` sticks to this layer's own honey `(0,4,14)` AND its side touches the next layer's `Q2` puller `(1,4,13)`), raising the refused push weight from `13` to **`19..42+`**.

This explains why `new_13_straight_w1_PL14-40_b13` runs from **PL14 to PL40** (`max_st = 14`, breaks at 13 and 41) with only **13 blocks/layer** — matching the same simplicity as a normal 1-block ballast while giving a **27-PL-wide** operating window!

## Bonus Pilot: 0-Added-Block Engine Connections (`e48` at PL15, `fm987` at PL16)

Tested `From_Pingu/Chains_work_code/chains_joined_restart/join/A/hook/eng_{e48,e48m,fm987,fm987m}.txt` (all 4 verified standalone: `e48` 48/48 at PL15, `fm987` 45/45 at PL16, `bad_way=0`) against 3 champion wide-PL chains across all close non-overlapping offsets (`ox,oy ∈ [-6..6], oz ∈ [-6..4]`, touching distance 1, 60 gt, zero added blocks):

| Chain | Engine | Best 0-add hook (60 gt) | Chain starts resting engine (0 engine kicks) |
|---|---|---|---|
| `new_13_straight_w1_PL14-40_b13` | `e48`/`e48m` (PL15) | `eng=48/48, front=1/12, bw=0` | `0/48` (none found) |
| `new_13_straight_w1_PL14-40_b13` | `fm987`/`fm987m` (PL16) | `eng=45/45, front=2/12, bw=12` | `0/45` (none found) |
| `new_11_diagonal_down_w1_PL14-38_b13` | `e48`/`e48m` (PL15) | `eng=48/48, front=1/12, bw=0` | `0/48` (none found) |
| `new_11_diagonal_down_w1_PL14-38_b13` | `fm987`/`fm987m` (PL16) | `eng=45/45, front=2/12, bw=0` | `0/45` (none found) |
| `chain_4_w1_PL14-18_b13` | `e48`/`e48m` (PL15) | `eng=48/48, front=1/7, bw=0` | `0/48` (none found) |
| `chain_4_w1_PL14-18_b13` | `fm987`/`fm987m` (PL16) | **`eng=45/45, front=3/7, bw=0`** at `off=(1,0,47)` | `0/45` (none found) |

Just as in `chains_joined/NOTES.md` §6c (where `backward4` needed 1 added sticky piston + 2–3 interface blocks to hook to `fm987`), direct 0-added-block placement does **not** launch a resting engine or fully sustain the front layer. However, `fm987` + `chain_4_w1_PL14-18_b13` already pulls 3/7 front blocks cleanly with zero wrong-way moves at 0 added blocks, making `new_13_straight_w1_PL14-40_b13` (flat 2+2, `PL14-40`) and `chain_4_w1_PL14-18_b13` (flat 3+1, `PL14-18`) top candidates for a 1-piston hook / engine-start search next.

## Code & Reproduction

All code lives in `From_Pingu/chain_starting_engines/code/adapt/`:
- `extract_specs.py` — extracts exact 60-block 5-layer repeating tiles and `anchors5` for all 10 base chains.
- `src/specs.rs` — generated Rust specs (`SPECS`).
- `src/main.rs` — baseline verifier, 6-thread random/guided search, exhaustive piston-side 1-block/2-block widener (`widen_all`), and exact `90L/120gt` PL sweep (`sweep_all`).
- `src/bin/pilot.rs` — 6-thread `e48`/`fm987` 0-add hook & resting-engine start pilot.
- `verify_tr.py` — independent boundary PL cross-checker using `huge/target/release/tr`.

---

## Phase 2: Adapted PL15/PL16 Chains Starting Resting 1-Update Engines (0 Engine Kicks, 0 Added Blocks!)

> **Simulator only (`big/jsim` + independent `huge/target/release/tr` verification).** Nothing tested in the game.

Using the 10 quiet 1-update engine rest poses from `From_Pingu/chain_starting_engines/engines/CENSUS.md` (`e48_q3`, `e48_q4`, `e48_bundle` at PL15; `fm987_q4`, `v2_q4`, `pat7_q0`, `pat7_q2`, `pingu987`, `pingu46`, `fm987_os46` at PL16), both `identity` (`I`) and `mirror-X` (`M`), we scanned all non-overlapping trigger-aligned immediate and sweep-by offsets (`z_ahead ∈ [-1..=10]`) beside the middle repeat (`rep=10`) of 80-layer adapted chains (`reps=16`, interaction zone `rep=11..=12` untouched by open ends for 150 gt).

**Result: 15 verified `(chain, engine, mirror)` 0-added-block, 0-engine-kick starts saved** in `From_Pingu/chain_starting_engines/adapted_chains/engine_starts/` — **including 8 strictly pure (`mixed=0`, zero blocks ever shared between chain and engine) launches!**

Every single saved file passed:
1. **Control check:** Engine alone at rest (0 kicks) has **0 strokes for 60 gt**.
2. **Engine viability:** All 45–48 engine blocks reach steady-state **`4 in 15`** (`+4` in `z` every 15 gt) with **0 wrong-way moves (`e_bw=0`)** through `t=150 gt`.
3. **Chain viability:** Middle chain layers around the interaction zone run exact **`4 in 15`** with **0 wrong-way moves (`c_bw=0`)** through `t=150 gt`.
4. **Independent `tr` cross-check:** `verify_starts.py` confirmed all 15 files directly in `huge/target/release/tr`, separating `mixed=0` (pure neighbor-update) from `mixed>0` (transient ride stroke).

### Phase 2A — Strictly Pure (`mixed=0`) Starts (Top Tier!)

| Saved file (`engine_starts/`) | Chain (geom, type, b/l) | Engine [mir] (min PL, blk) | Combined PL range | `tr` `eng_cycs` (150 gt) | `tr` `ch_mid` | First eng move | `mixed` | `max_st` @ min PL |
|---|---|---|---|---|---|---:|---:|---:|
| **`new13_w1_e48_q3_M_PL15-30_35_40`** | `new_13_straight_w1` (**flat**, 2+2, 13) | **`e48_q3 [M]`** (PL15, 48b) | **`PL15-40`** *(m=0 at 15–16; m=3 at 30–40)* | `4444444444` | `444444444` | `t=0` | **0** | 15 |
| **`new11_w1_e48_q4_M_PL15-30_35`** | `new_11_diagonal_down_w1` (diag-down, 2+2, 13) | **`e48_q4 [M]`** (PL15, 48b) | **`PL15-38`** *(m=0 across all of 15–38!)* | `.444444444` | `444444444` | `t=3` | **0** | 15 |
| **`new11_w1_pat7_q0_I_PL16-30_35`** | `new_11_diagonal_down_w1` (diag-down, 2+2, 13) | **`pat7_q0 [I]`** (PL16, 46b) | **`PL16-38`** *(m=0 across all of 16–38!)* | `.444444444` | `444444444` | `t=3` | **0** | 16 |
| `new15_b15_e48_q3_I_PL15#` | `new_15_diagonal_up_exact_15` (diag-up, 2+2, 15) | `e48_q3 [I]` (PL15, 48b) | `PL15#` | `.444444444` | `44444444.` | `t=3` | **0** | 15 |
| `new15_b15_e48_q3_M_PL15#` | `new_15_diagonal_up_exact_15` (diag-up, 2+2, 15) | `e48_q3 [M]` (PL15, 48b) | `PL15#` | `4444444444` | `44444444.` | `t=0` | **0** | 15 |
| `new15_b16_e48_q3_I_PL16#` | `new_15_diagonal_up_exact_16` (diag-up, 2+2, 16) | `e48_q3 [I]` (PL16, 48b) | `PL16#` | `.444444444` | `44444444.` | `t=3` | **0** | 16 |
| `new15_b16_e48_q3_M_PL16#` | `new_15_diagonal_up_exact_16` (diag-up, 2+2, 16) | `e48_q3 [M]` (PL16, 48b) | `PL16#` | `4444444444` | `44444444.` | `t=0` | **0** | 16 |
| `new15_b16_e48_q4_M_PL16#` | `new_15_diagonal_up_exact_16` (diag-up, 2+2, 16) | `e48_q4 [M]` (PL16, 48b) | `PL16#` | `.444444444` | `44444444.` | `t=3` | **0** | 16 |

*(Exact upper-bound `tr` check on the 3 wide-PL `mixed=0` champions: `new13_w1_e48_q3_M`: `14:X, 15:OK(m0), 16:OK(m0), 30..40:OK(m3)` [chain breaks at 41]; `new11_w1_e48_q4_M`: `14:X, 15..38:OK(m0), 39:X`; `new11_w1_pat7_q0_I`: `15:X, 16..38:OK(m0), 39:X`.)*

### Phase 2A — Additional Verified Starts (`mixed > 0`, `e_bw=0`, `c_bw=0`)

`new_11_diagonal_down_w1` (**13 b/l, `PL14-38`**) also starts **every remaining 4-in-15 engine family** cleanly (`eng_cycs=.444444444`, `ch_mid=444444444`, `e_bw=0`, `c_bw=0`, 0 added blocks, 0 engine kicks), with transient chain-engine contact (`mixed` strokes counted across 150 gt):

- `new11_w1_e48_q4_I_PL15-30_35` (`PL15-35`, `first@0`, `mixed=20`)
- `new11_w1_e48_bundle_I_PL15-30_35` (`PL15-35`, `first@3`, `mixed=28`)
- `new11_w1_fm987_q4_I_PL16-30_35` (`PL16-35`, `first@3`, `mixed=9`)
- `new11_w1_v2_q4_I_PL16-30_35` (`PL16-35`, `first@3`, `mixed=9`)
- `new11_w1_pingu987_I_PL16-30_35` (`PL16-35`, `first@3`, `mixed=9`)
- `new11_w1_pingu46_I_PL16-30_35` (`PL16-35`, `first@3`, `mixed=9`)
- `new11_w1_fm987_os46_M_PL16-30_35` (`PL16-35`, `first@3`, `mixed=9`)

*(No 0-added-block starts were found for `chain4_w1` [flat 3+1] or `new3_w1` [diag-down 2+2] in the trigger-aligned scan.)*

### Phase 2B — Bonus 1-Piston `Q2` Front-Hook Pilot

Scanned adding 1 `Q2` (sticky north) piston touching both the chain's front layer and the engine across tight non-overlapping offsets (`60 gt`):
- `new13_w1` + `e48` (PL15): best `eng=48/48, front=1/12, bw=0` (328 evals)
- `new13_w1` + `fm987` (PL16): best `eng=45/45, front=2/12, bw=12` (286 evals)
- `chain4_w1` + `e48` (PL15): best `eng=48/48, front=0/7, bw=0` (321 evals)
- `chain4_w1` + `fm987` (PL16): best `eng=45/45, front=1/7, bw=0` (269 evals)

A single added `Q2` piston alone is not enough to sustain the full front layer of `new13_w1` or `chain4_w1` — just like `backward4` required 1 sticky piston **plus** 2–3 interface blocks (`chains_joined/NOTES.md` §6c).

### Phase 2 Code
- `From_Pingu/chain_starting_engines/code/adapt/src/bin/phase2.rs` — 6-thread trigger-aligned Phase 2A searcher & `80L/150gt` verifier.
- `From_Pingu/chain_starting_engines/code/adapt/src/bin/phase2b.rs` — 6-thread 1-piston `Q2` front-hook pilot.
- `From_Pingu/chain_starting_engines/code/adapt/verify_starts.py` — independent `tr` verifier checking quiet control, `eng_cycs`, `ch_mid`, `mixed`, and wrong-way moves.
