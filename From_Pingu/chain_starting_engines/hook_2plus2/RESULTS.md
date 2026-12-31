# Hooking 4-in-15 Engines to Wide-PL `2+2` Chains (`hook_2plus2`)

> **Simulator only.** Every result below was tested in `big/jsim` and cross-checked independently in `huge/target/release/tr` (Minecraft Java 26.3 piston/redstone rules). Nothing has been tested in the game.

## Headline Results

We did **not** yet close a full `engine + 2+2 chain + engine` machine below `PL18`. However, we achieved **two major breakthroughs** on the newly adapted wide-PL `2+2` chains (`new_13_straight_w1_PL14-40_b13` flat `2+2` and `new_11_diagonal_down_w1_PL14-38_b13` diag-down `2+2`):

1. **First `PL16` rear hooks on `2+2` chains (`2` full PL below the `PL18` `backward4` ceiling!)** — verified `PL16–PL26+`, `max_st = 16`, `bw = 0`, **0 added blocks on `fm987`** + just **1 added `cyan_glazed_terracotta`** on the last chain layer (`add_m`):
   - `rear_new13_fm987_c0_PL16` (flat `2+2` `new_13_straight_w1` + `fm987 c0`)
   - `rear_new11_fm987_c1_PL16` (diag-down `2+2` `new_11_diagonal_down_w1` + `fm987 c1`)
   - Both break cleanly at `PL15` (`max_st = 14`, engine stalls).
2. **First closed `engine + 2+2 chain + engine` machines — verified 900 gt, `bw = 0`, wide PL windows up to `PL22–PL38`:**
   - **Flat `2+2` (`new_13_straight_w1`):** `e48 + 10·new13 + fm987` (`216b, 13k`, **`PL22–38`**), `e48 + 15·new13 + fm987` (`281b, 17k`, **`PL22–38`**), `fm987m + 10·new13 + fm987` (`213b, 13k`, **`PL23–38`**).
   - **Diag-down `2+2` (`new_11_diagonal_down_w1`):** `e48 + 10·new11 + fm987` (`216b, 13k`, **`PL22–27`**), `fm987m + 10·new11 + fm987` (`213b, 13k`, **`PL23–27`**).

## Seam Diagnosis: Why `2+2` Rear Is Easy (`PL16`) While `2+2` Front Is Hard (`PL22`)

In both `new_13_straight_w1` (flat) and `new_11_diagonal_down_w1` (diag-down), layer `L` has an 8-block body (`7 G + 1 R`), 2 `P3` pushers (`facing=south`), 2 `Q2` pullers (`facing=north`), and 1 seam `R(3)` redstone block:

- **Rear end (`L` capped by engine replacing `L+1`):** `L` only needs its 2 `P3` pushers pushed from behind (`+z`) at `L`'s pusher-rest+1 ticks — **not** 3 pistons as in `backward4`. Keeping `L+1`'s `R(3)` (`kn=2`) and adding 1 `cyan_glazed_terracotta` (`add_m`) lets `fm987` (`c0`/`c1`, **0 added engine blocks**) carry the rear cleanly at **`PL16`**.
- **Front end (`L` pulled by engine replacing `L-1`):** Ablation of layer `11` in `new_13_straight_w1` showed **both** `Q2` pullers (`y=1` and `y=4`, **`dy = 3` apart!**) plus `R(3)` (`y=3`) must be driven across the full vertical span (`b5lo`: 5 slime cells `[(bx,1..4,bz), (bx,1,bz-1)]`).
  - With `e48 c0` (standalone `max_st = 15`), `b5lo` requires 4 added slime blocks + 3 seam blocks (`15 + 4 + 3 = 22` -> **`PL22`**).
  - With `fm987m c1` / `v2m c1` (standalone `max_st = 16`), `b5lo` requires 4 added slime blocks + 3 seam blocks (`16 + 4 + 3 = 23` -> **`PL23`**).
  - A **1-block split `c0`/`c1` hook** on `fm987m` (`(4,1,0) honey_block`, placing `Q2(1)` on `c0` and `R(3),Q2(4)` on `c1`) kept `engine = 6/6, max_st = 18, bw = 0` for 90 gt in `tr`, but failed to sustain the chain (`c = 0/6`, including all 1-block collision-free additions around `x=4,5, y=0..5, z=-1..2`).
  - `new_3_diagonal_down_w1_PL13-26_b13` (where the 2 `Q2`s are adjacent, `dy = 1`) failed both `pattern_front` and `rear` scans cleanly (0 seeds at `PL16`, `0/65` even with full layer `11` when layer `10` is dropped).
  - `chain_1_w1` and `chain_2_w1` produced 0 hits under `pattern_front` (`SCAN_PL=25, MAX_ADD=6`).

## Verified Saved Machines (`From_Pingu/chain_starting_engines/hook_2plus2/`)

All saved files have `.txt`, `.layers`, and `.kicks`.

### Closed `engine + 2+2 chain + engine` Loops (900 gt in `huge/target/release/tr`)

| File prefix | Chain (geom, type) | Front / Rear | N | Blocks | Kicks | Verified PL (no gaps) | Breaks (below / above) | Cycle-0 note |
|---|---|---|---:|---:|---:|---|---|---|
| `closed_new13_N10_e48_fm987_PL22` | `new_13_straight_w1` (flat, 2+2) | `e48 c0` / `fm987 c0` | 10 | 216 | 13 | **`PL22–38`** | 21 / 39–40 | 1 terracotta moves 3/4 in cycle 0; 216/216 for cycles 1–59 (`t=15..900 gt`, `bw=0`) |
| `closed_new13_N15_e48_fm987_PL22` | `new_13_straight_w1` (flat, 2+2) | `e48 c0` / `fm987 c0` | 15 | 281 | 17 | **`PL22–38`** | 21 / 39–40 | Same (`T` on `l=17` moves 3/4 in cycle 0; 281/281 for cycles 1–59, `bw=0`) |
| `closed_new13_N10_fm987m_fm987_PL23` | `new_13_straight_w1` (flat, 2+2) | `fm987m c1` / `fm987 c0` | 10 | 213 | 13 | **`PL23–38`** | 22 / 39–40 | Same (`T` on `l=17` moves 3/4 in cycle 0; 213/213 for cycles 1–59, `bw=0`) |
| `closed_new11_N10_e48_fm987_PL22` | `new_11_diagonal_down_w1` (diag-down, 2+2) | `e48 c0` / `fm987 c1` | 10 | 216 | 13 | **`PL22–27`** | 21 / 28–30 | Same (`T` on `l=22` moves 3/4 in cycle 0; 216/216 for cycles 1–59, `bw=0`) |
| `closed_new11_N10_fm987m_fm987_PL23` | `new_11_diagonal_down_w1` (diag-down, 2+2) | `fm987m c1` / `fm987 c1` | 10 | 213 | 13 | **`PL23–27`** | 22 / 28–30 | Same (`T` on `l=22` moves 3/4 in cycle 0; 213/213 for cycles 1–59, `bw=0`) |

*Note on `T` in cycle 0:* the added rear `cyan_glazed_terracotta` sits 1 block ahead of its steady-state resting offset at `t=0`, so on cycle 0 it makes 3 moves (`t=3, 6, 9`, stroke sizes `[11, 14, 16]`), and on every cycle `1..59` (`t=15..900 gt`) it makes all 4 moves (`t=15, 18, 21, 24`, stroke sizes `[9, 11, 14, 16]`). Zero wrong-way moves (`bw=0`) occur at any tick.

### Standalone Rear Hooks (Extended +30 layers in front, 150 gt in `tr`)

| File prefix | Chain | Rear engine | Added (eng / chain) | Verified PL | Breaks below | `max_st` | `bw` |
|---|---|---|---|---|---|---:|---:|
| `rear_new13_fm987_c0_PL16` | `new_13_straight_w1` (flat 2+2) | `fm987 c0` (45b) | `0` / `1` terracotta | **`PL16–26+`** (10/10 rear cycles `45/45`, `ch13..17` `66/66`) | `PL15` (`0/45`) | **16** | **0** |
| `rear_new11_fm987_c1_PL16` | `new_11_diagonal_down_w1` (diag-down 2+2) | `fm987 c1` (45b) | `0` / `1` terracotta | **`PL16–26+`** (10/10 rear cycles `45/45`, `ch18..22` `66/66`) | `PL15` (`0/45`) | **16** | **0** |

*Also tested (not yet solved):* `rear_new13_pl15/` (`e48`/`e48m` at `PL15`) reached `t=30` (`2` full cycles, `153` moves, `mst=15`) on `e48 c2` before stalling.

### Standalone Front Hooks (`90+ gt` in `big/jsim` + `tr`, `bw = 0`)

| File prefix | Chain | Front engine (seg, added) | `PL_min` | `max_st` |
|---|---|---|---:|---:|
| `front_new13_e48_c0_PL22` | `new_13_straight_w1` | `e48 c0`, +4 slime | **`PL22`** | 22 |
| `front_new13_fm987m_c1_PL23` | `new_13_straight_w1` | `fm987m c1`, +4 slime | **`PL23`** | 23 |
| `front_new13_v2m_c1_PL23` | `new_13_straight_w1` | `v2m c1`, +4 slime | **`PL23`** | 23 |
| `front_new11_e48_c0_PL22` | `new_11_diagonal_down_w1` | `e48 c0`, +4 slime | **`PL22`** | 22 |
| `front_new11_fm987m_c1_PL23` | `new_11_diagonal_down_w1` | `fm987m c1`, +4 slime | **`PL23`** | 23 |
| `front_new11_v2m_c1_PL23` | `new_11_diagonal_down_w1` | `v2m c1`, +4 slime | **`PL23`** | 23 |

*(Intermediate exploratory outputs also remain in `br_new13_pl25/`, `br_new11_pl25/`, `pf_new13/`, `pf_new11/`, `rear_new13_pl16/`, `rear_new11_pl16/`, `rear_new13_pl15/`, `front_new13_pl16_all/`, `front_new13_pl17/`.)*

## Why `PL15–17` Remains Open & Highest-Leverage Next Step

Our data pinpoint the **exact** bottleneck:
- The **rear** of a wide-PL `2+2` chain is **already solved at `PL16`** (beating `backward4`'s `PL18` rear ceiling by 2 full PL with zero added engine blocks).
- The **front** of `new_13_straight_w1` / `new_11_diagonal_down_w1` hits `PL22` only because both `Q2` pullers (`dy=3` apart) plus `R(3)` ride on the single heavy `r=4` segment (`e48 c0` = 15, `fm987m c1` = 16).
- **To break below `PL18` (`PL16–17`):**
  1. **Add 1 extra sticky piston on `fm987`'s `c3` (`12`) or `e48`'s `c1`/`c2` (`14`)** or design a **1-layer front adapter** (like `hook.rs` did with `w2`) so the engine doesn't carry the entire 5-cell `b5lo` bridge on a `15–16`-block segment.
  2. **Synthesize/adapt a `2+2` flat chain whose 2 `Q2` pullers are adjacent (`dy = 1`)** or whose front seam uses `1` pull + `1` engine-compatible side contact, and plug it directly into the already-proven `PL16` rear hook!
  3. **Polish `rear_new13_pl15/r0_e48_c2`** (`t=30` at `PL15` already achieved) toward a `PL15` rear hook.

## Phase 2: `3+1 → 2+2` Hybrid Transition Search (`hyb_polish`)

We tested closing `[PL16 front engine + 3+1 chain] —(transition)—> [2+2 chain + PL16 rear engine]` across `weak/{w0,w1,w2}` (`PL16–26` `3+1` fronts) and our verified `PL16` rear hooks (`rear_new13_fm987_c0_PL16` flat `2+2` and `rear_new11_fm987_c1_PL16` diag-down `2+2`), including `strip_m1` (stripping the +1-block widener on boundary layer `m1` down to a clean `12 b/l` `PL12#` layer while keeping it on repeating layers away from the seam), `drop_lk` / `drop_m1`, `S↔H` parity swaps, extra kick positions, and direct mutations around failing seam pistons.

**Outcome:** **No `3+1 → 2+2` hybrid closed for `≥ 90 gt` / `900 gt` at `PL16` or `PL17` yet** (so no unverified machines were saved into `hybrid_3to2/`). However, fixing a `3`-block Y-offset error in `b5lo` alignment (reducing missing bridge cells from `4` to `2` across all 5 phases, rest-matched!) pushed us to **1 block away from cycle-0 closure at `PL16`** and **full cycle-0 closure (`t=29`, `bad=0`) at `PL17`**.

### Best `hyb_polish` Results (`big/jsim` + `huge/target/release/tr`, `UNTIL=150`)

| Pairing (front `lk` + rear `m1`, offset) | `PL` | Best reached | `max_st` | `strip_m1` | Key seam edit (`dlk`, `dm1`, `par`, `mix`) | Exact bottleneck |
|---|---:|---|---:|---|---|---|
| `w2 (lk=3)` + `new13 (m1=17)`, `[-13, 1, -23]` (`2` miss) | **16** | `t=14, bad=1` (**136/137**) | **16** | `false` | `lk+=[3,4,-6]R`, `m1+=[3,3,-7]R,[2,4,-9]S,[3,4,-9]S`, `dlk=1, dm1=512, par=true, mix=21857` | `dm1=512` drops `[4,4,-7]R`, so at `t=12` `r17 [4,1,-10] P3` fires (3/4, retracts at `t=15`) instead of `[4,5,-8] Q2`; `cyc1 bad=65` |
| `w2 (lk=3)` + `new11 (m1=22)`, `[-18, -1, -14]` (`2` miss) | **16** | `t=14, bad=1` | **16** | `false` | `dlk=3, dm1=5376, par=true, mix=1719` (`sm1=true` also hit `bad=1` at `dm1=1280/3456`) | Same single failing piston `[4,1,-10]` |
| `w2 (lk=3)` + `new13 (m1=17)`, `[-13, 1, -23]` (`2` miss) | **17** | **`t=29` (cyc 0 `bad=0`)**, `cyc1 bad=61` | **17** | `false` (`true` also `bad=61`) | **`lk+=0`**, `m1+=[3,3,-7]R,[2,4,-9]S,[3,4,-9]S,[4,4,-11]P3,[5,1,-8]P2`, `dlk=1, dm1=7684, par=true, mix=13648` | `cyc 1` fails in `f2`/`f3` |
| `w2 (lk=3)` + `new13 (m1=17)`, `[-13, -2, -23]` (`4` miss) | **17** | **`t=29` (cyc 0 `bad=0`)**, `cyc1 bad=56` | **17** | **`true`** | Slimmed: `lk+=3S+3H`, `m1+=[4,3,-9]H`, `dlk=1, dm1=4, par=false, mix=0, ek=[]` | `f3 [2,4,-8] P3` extends at `t=12` and misses its 0-tick retraction (`t=15`), shifting `f3` +3 gt late so `f2 [2,1,-7] P3` stalls at `t=15` |
| `w2 (lk=3)` + `new11 (m1=22)`, `[-18, -4, -14]` (`4` miss) | **17** | **`t=29` (cyc 0 `bad=0`)**, `cyc1 bad=71` | **17** | `false` | `dlk=1, dm1=384, par=true, mix=4377` | Same `t=12` retraction slip on `f3 [2,4,-8] P3` |
| `w2 (lk=3)` + `new13 (m1=12)`, `[-8, 1, -32]` (`5` buf) | **16 / 17** | `bad=5` (`PL16`) / `bad=2` (`PL17`) | 16 / 17 | `false` / `true` | `PL17`: `dlk=0, dm1=5632` | Decoupled from `fm987` rear; still stops at `t=14` |
| `w2 (lk=3)` + `new11 (m1=17)`, `[-13, -6, -23]` (`5` buf) | **16 / 17** | `bad=68` (`PL16`) / `bad=4` (`PL17`) | 16 / 17 | `false` / `true` | `PL17`: `dlk=3, dm1=3200` | Decoupled from `fm987` rear; still stops at `t=14` |
| `w1 (lk=3)` + `new13 (m1=17)`, `[-12, 1, -21]` (`2` miss, `125b`) | **16 / 17** | `bad=3` (`PL16`) / `bad=4` (`PL17`) | 16 / 17 | `false` / `true` | `dlk=7, dm1=1540` | Stops at `t=14` |
| `w0 (lk=4)` + `new13 (m1=13)`, `[-9, -1, -30]` (`2` miss, flat) | **16** | `bad=6` | 16 | `false` | `dlk=1, dm1=1536` | Stops at `t=14` |

*(Also checked `e48_q3`: since no `PL16`/`PL17` closed hybrid passed 900 gt, zero-adapter `e48_q3` startup was not run.)*

### Key Diagnostic Insight for Follow-Up

1. **Exact 5-beat rhythm matches:** In `w2 (lk=3) + new13 (m1=17) / new11 (m1=22)`, the seam pistons already fire on `t = 0, 3, 6, 9, 12` cleanly in cycle 0 (`f2 [2,3,-5] Q2` pulls at `t=9`, `m1` drives `t=0, 3, 6, 12`).
2. **Exact cycle-1 bug (`t=12 → t=15`):** On the `PL17 t=29` states, every single block moves `4/4` in cycle 0, but `f3 [2,4,-8] P3` (at `[2,4,-4]` by `t=12`, with `[2,5,-6] R` pushed forward to `[2,5,-3]`) stays extended from `t=12` to `t=15` because dropping `[3,4,-7] Q2` (`dlk=1`) removes its `t=12` neighbor update. Similarly, on the `PL16 bad=1` `w2+new13` state (`136/137`), `r17 [4,1,-10] P3` fires at `t=12` instead of `r17`'s upper `Q2` because `dm1=512` drops `[4,4,-7] R`.
3. **Highest-leverage next attempt:** Engineer a **1-tick neighbor update** at `t=12` adjacent to `f3 [2,4,-8] P3` (or `r17 [4,1,-10] P3`) without adding net `Q2(9)` weight, OR test a `2`-layer custom transition `T1, T2` (`w2 lk=3` → `T1` → `T2` → `new13/new11`) where `T1` keeps `f3`'s retraction update intact.

## Code & Reproduction

All Rust tools live in `From_Pingu/chain_starting_engines/code/hook_2plus2/` (built offline with `source ./env.sh && taskset -c 0-5 cargo build --release --offline -j6`, using `big/jsim`):
- `src/lib.rs` — engine loader, repeating 5-layer tile builder (from interior layers `5..10`), automatic `profile_chain` seam extractor, `fly_check`, `verify_full`.
- `src/bin/front.rs` — multi-threaded geometric + EVO front-hook searcher (`LOOSE=1` mode).
- `src/bin/rear.rs` — multi-threaded geometric + EVO rear-hook searcher (found both `PL16` rear hooks).
- `src/bin/pattern_front.rs` — exact `b5lo` front-bridge sweep across all engines/segments (found all 6 `PL22–23` front hooks).
- `src/bin/polish.rs` — multi-segment neutral-drift/SA repair binary.
- `src/bin/exact_front.rs`, `src/bin/try_bridge.rs`, `src/bin/close.rs`, `src/bin/verify.rs` — diagnostic bridge tests, loop closer, and verifier.
- `src/bin/hybrid.rs`, `src/bin/trans.rs`, `src/bin/hyb_polish.rs` — Phase 2 `3+1 → 2+2` hybrid transition search/polish tools (`hyb_polish` supports `FRONT=w0|w1|w2`, `VAR=new11|new13`, `LK=`, `M1=`, `OFF=`, `SEED=all|b4|top0|t29|best16`, `STRIP_M1=0|1`, auto `b5lo` missing-cell seeding, `S↔H` flips, 1-step shifts, and targeted failing-block mutations).
