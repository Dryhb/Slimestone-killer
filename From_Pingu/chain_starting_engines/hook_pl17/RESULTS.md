# Researcher B Results: Breaking `PL18` for Closed `engine + chain + engine` (4 in 15 = 5.333 b/s)

> **Simulator only.** Everything was verified in `huge/target/release/tr` (compiled directly against `big/jsim`; `diff -rq small/jsim/src big/jsim/src` is empty / byte-identical). Nothing was tested in the game.

## Breakthrough Summary

We broke the previous `PL18` record (`closed/b1`, `PL18-24`, 211b; `diet_b`, `PL18-19`, 207b) down to **`PL17`** — and beat `b1`'s upper push limit at the same time — by running the previously skipped **`EXTRA=2 TRIES=24`** bigger-body `rear` search at `LIMIT=17`!

1. **Wide-PL Champion — `pl17-28_pat7_f124_v2m_L12_b271` (`PL17-28`, 271 blocks):**
   - `pat7` (front) + **12 layers** of newly discovered body `f124` (size 10, `d=[-2,-1,-1]`, `sticky=[F,F,F]`, `fill=[[1,1,2]]`) + `v2m` (rear, `add = [([5,2,1], Honey), ([5,2,2], Slime)]`).
   - Exact verified range (900 gt steady-state `t=30..900`, all 271 blocks exact `4 in 15`, `bad_way = 0`, `max_stroke = 17`): **`PL17-28`** (breaks at `16` and `29`). Note: 19 blocks have a 1-cycle startup transient during `t=0..15` (`c1 == c2` for all 271 blocks from `t=15` onward).
   - Beats `closed/b1` (`PL18-24`) by **−1 on the lower bound and +4 on the upper bound**!
2. **Zero-Transient `PL17#` Champions (239–244 blocks, `t=0..900` clean):**
   - `pl17_exact_e48m_f122_v2m_L10_b244` (`e48m` front with **`add=[]`**, 10L `f122`, `v2m` rear, 244b) — **`PL17#`**, 900 gt from `t=0` (`16: X@0`, `17: OK`, `18: X@15`).
   - `pl17_exact_e48m_f122_fm987m_L10_b243` (243b) — **`PL17#`**, 900 gt from `t=0`.
   - `pl17_exact_diet_e48m_f122_fm987m_L10_b239` (lightest via `diet`, **239b**) — **`PL17#`**, 900 gt from `t=0`.
3. **Mod-5/Mod-10 Lengthening Verified (`+10` layers, exact shift `(-20, -10, -18)` keeping honey/slime parity):**
   - `pl17-28_pat7_f124_v2m_L22_b411` (**22L/411b**): **`PL17-28`**, 900 gt (`t>=30`, `bw=0`, `max_stroke=17`, breaks at `16` and `29`).
   - `pl17_exact_e48m_f122_v2m_L20_b384` (**20L/384b**): **`PL17#`**, 900 gt (`t>=0`, zero transient, `bw=0`, `max_stroke=17`).
   - As predicted in `HANDOVER_join.md`, `+5` layers (`r5_L17`) swaps honey/slime parity at the tail and breaks at `t=30`, whereas `+10` keeps parity and runs cleanly forever.
4. **Pure (`mixed=0`) Resting `e48_q3` Starts from the Middle Chain (0 engine kicks, 0 added blocks!):**
   - `r5_L22_starts_e48_q3_I` (`pl17-28_pat7_f124_v2m_L22_b411` + `e48_q3 [I]` at `(-24, -6, -22)`): **`PL17-26`** (`c=OK`, `e=OK`, `mixed=0`, breaks at `16` and `27`; verified 180 gt).
   - `r5_L22_starts_e48_q3_I_alt` (at `(-26, -7, -23)`): **`PL17-22+`** (verified `17, 18, 22`, `c=OK`, `e=OK`, `mixed=0`; `e` breaks at `28`, `16` breaks `c`).
   - `r0_L20_starts_e48_q3_I` (`pl17_exact_e48m_f122_v2m_L20_b384` + `e48_q3 [I]` at `(-24, -6, -14)`): **`PL17#`** (`c=OK`, `e=OK`, `mixed=0`, breaks at `16` and `18`; verified 180 gt).

## Saved Verified Files (`From_Pingu/chain_starting_engines/hook_pl17/`)

All files below have `.txt`, `.kicks`, and `.layers`.

| File prefix | Front + Chain + Rear | Layers | Blocks | Verified PL (breaks below / above) | Transient | Max stroke | Window |
|---|---|---:|---:|---|---|---:|---|
| **`pl17-28_pat7_f124_v2m_L12_b271`** | `pat7` + `f124` + `v2m` | 12 | 271 | **`PL17-28`** (16 / 29) | 19 blk @ `t=0..15` (`c1==c2`) | 17 | 900 gt |
| `pl17-28_pat7_f124_fm987m_L12_b271` | `pat7` + `f124` + `fm987m` | 12 | 271 | **`PL17-28`** (16 / 30; 29 not run) | 19 blk @ `t=0..15` | 17 | 900 gt |
| **`pl17-28_pat7_f124_v2m_L22_b411`** | `pat7` + `f124` + `v2m` | 22 | 411 | **`PL17-28`** (16 / 29) | 19 blk @ `t=0..15` | 17 | 900 gt |
| **`pl17_exact_diet_e48m_f122_fm987m_L10_b239`** | `e48m` + `f122` + `fm987m` (`diet`) | 10 | 239 | **`PL17#`** (16 / 18) | none (`t>=0`) | 17 | 900 gt |
| `pl17_exact_e48m_f122_fm987m_L10_b243` | `e48m` + `f122` + `fm987m` | 10 | 243 | **`PL17#`** (16 / 18) | none (`t>=0`) | 17 | 900 gt |
| `pl17_exact_e48m_f122_v2m_L10_b244` | `e48m` + `f122` + `v2m` | 10 | 244 | **`PL17#`** (16 / 18) | none (`t>=0`) | 17 | 900 gt |
| **`pl17_exact_e48m_f122_v2m_L20_b384`** | `e48m` + `f122` + `v2m` | 20 | 384 | **`PL17#`** (16 / 18) | none (`t>=0`) | 17 | 900 gt |
| **`r5_L22_starts_e48_q3_I`** | `L22` + resting `e48_q3 [I]` | 22 | 459 | **`PL17-26`** (16 / 27), **`mixed=0`** | `e48` starts from chain | 17 | 180 gt |
| `r5_L22_starts_e48_q3_I_alt` | `L22` + resting `e48_q3 [I]` | 22 | 459 | `PL17-22+` (`e` breaks 28), **`mixed=0`** | `e48` starts from chain | 17 | 180 gt |
| **`r0_L20_starts_e48_q3_I`** | `L20` + resting `e48_q3 [I]` | 20 | 432 | **`PL17#`** (16 / 18), **`mixed=0`** | `e48` starts from chain | 17 | 180 gt |

*(Also 7 additional verified `PL17#` sister hits in `code/hook_pl17/join/A/hook/closed_pl17/`: `r1, r2, r3, r6, r8, r11, r13, r20`, and `r9` at `PL17-28`.)*

## Full Experimental Matrix (What Passed vs Failed / Best Blockers)

### Track 1: Proven `sjs` Codebase (`PL17` & `PL16`)

| Experiment | Target PL | Result | Notes / Blocker |
|---|---:|---|---|
| Engine standalone stroke check | — | `e48/e48m`: max **15**; `fm987/v2/pat7`: max **16** | `fm987/v2` `c3` (`01111`, rest 0) is only **12** blocks at `t=12`, `c0` (`11110`, rest 4) is **13** at `t=9`; `e48` `c2` is **14** at `t=12`, `c3` is **15** at `t=12`; `pat7` `c3` is **13** at `t=0`. |
| `rear` DFS `ADD=4 MORE=1 EVO=90` on `w0,w1,w2`, all 8 engines | `17` | best `t=21` (6 seeds, `fm987m/v2m`) | `e48/e48m/pat7` best `t=12`. |
| `rear` BFS (`VecDeque`) `ADD=3 MORE=1 EVO=60` on `w0,w1,w2`, all 8 engines | `17` | best `t=21` (17 seeds, `fm987m/v2m`) | `r17_bfs/r4` (`v2/fm987 rest 4`, `ADD=2`) achieved **`max_stroke=17`** (`301,303` cycle cleanly; only `302` re-powered @ `t=6`). |
| `rear` BFS `ADD=3 MORE=1 EVO=60` on `w0,w1,w2`, all 8 engines | `16` | best `t=12` | No closure on `backward4` at `PL16`. |
| `diet` `FLOOR=15 LAYERS=0` on `b1, diet_b, b0, b2, a2, a3` (277k runs) | `17` | **206b** (`b1`), still max **18** | Single locked stroke in `b1/diet_b`: `v2m c3` = 4 own slime + 3 bridge slime + 8 own pistons + 3 chain `P3` = 18. (`a2/a3`: 144b -> 136b, still max 20.) |
| `repair17` (`871k` runs locked, `2.04M` runs `ALLREAR=1`) on `r17_bfs/r4, r0, diet_b, b1` | `17` | best `t=18` (`r4`), `t=21` (`r0`) | Even with 37–41 mutable blocks across rear+last layer, `backward4` stayed stuck at `t=18/21`. |
| `rear` `pure` `EXTRA=2 TRIES=24 ADD=3 PER=2`, all 8 engines (`rx17_big`) | `17` | **575** `PL17` bodies / 273 families (in 6490/27618 shapes); `t=15` (10% jobs) | 22× more bodies than `TRIES=6` (26 bodies), but 174,600 jobs only finished 10% in 150s. |
| **`rear` `pure` `EXTRA=2 TRIES=24 ADD=2 PER=1`, `fm987,fm987m,v2,v2m` (`rx17_add2`)** | **`17`** | **HIT! 118 `t=48 who=0` rear hooks** | Found **`f124/f127/f122`** (size 10, `d=[-2,-1,-1]`) needing only **1** added Slime block on `v2/fm987 c3` (`12+3+1=16`, total `max=17`)! |
| **`hook_f124` on `f124, f127, f122`, all 8 engines** | **`17`** | **HIT! 19 `t=120 who=0` front hooks** | `e48m` (`add=[]`), `pat7`, `fm987`, `v2` all hooked cleanly. |
| **`rear` `ADD=2 MORE=1` on `hf124_17/h0..h8`, `fm987,fm987m,v2,v2m`** | **`17`** | **HIT! 134 `t=120 who=0` closures** | **10 verified `PL17#` + 3 verified `PL17-28` (900 gt)!** |
| `rear` `ADD=2 MORE=1` on `hf124_17/h0,h1,h4,h6`, `e48,e48m,pat7,pat7m` | `17` | best `t=12` | No `e48/pat7` rear closure found yet on `f124/f122`. |
| `rear` `ADD=2 MORE=1` on `hf124_17/h0,h1,h4,h6`, all 8 engines | `16` | best `t=3` | `f124/f122` themselves require `PL17` (`16` breaks). |
| `diet` `FLOOR=15` on `closed_pl17/r0, r4, r6` (102k runs) | `16` | **239b**, still max **17** | Saved `pl17_exact_diet_e48m_f122_fm987m_L10_b239`. |

### Track 2: Flat 3+1 `chain_4_w1_PL14-18_b13` Front Hook (`PL15/16/17`)

| Experiment | Target PL | Result | Notes |
|---|---:|---|---|
| `hook_c4w1` (`ONLY_Q2=1`, 3 alignments × 8 orientations × all 8 engines) | `16` / `15` | best `t=21` @ `PL16`, `t=12` @ `PL15` | Unfiltered kick on dropped `l0` pistons caused `t=0` panic on one `tr` check; `ONLY_Q2=0` is cleaner. |
| `hook_c4w1` (`ONLY_Q2=0`, 3 alignments × 8 orientations × all 8 engines) | `16` | best `t=24` (`c4w1_full_16/w1`, `v2`, **0 added blocks**) | Verified in `tr`: `L3` 7/8 (`0,3,6,12,15,18,24`), `L4` 8/8 (`0,3,6,9,15,18,21,24`), `ENG` 10/10 (`36gt`), `bw=0`, `max_stroke=16`! |
| `repair17 FRONT=1` on `c4w1_full_16/w0,w1,w2,w8,w10,w11` (580k runs) | `16` | `t=15` (improved moves `582 -> 618` on `e48`) | Did not reach `t=120` within 90s; worth a dedicated `tail()`-style `hook` port if pursuing `PL15/16` flat 3+1 later. |

## Body Definition of the Breakthrough `PL17` Chains (`f124` & `f122`)

Both use template `"4"` (`m4.txt`, size 10 = 7 glue + 2 redstone + 1 glass, `d = [-2, -1, -1]`, `order = 1`, `d5 = (-10, -5, -9)`):
- **`f124` (`PL17-28` closed!):** `glue = [[0,0,0],[0,2,0],[1,0,0],[1,1,0],[1,1,1],[1,2,0],[2,2,0]]`, `red = [[0,3,0],[1,0,-1]]`, `fill = [[1,1,2]]`, `v = [[0,1,-1],[0,2,0],[1,1,0],[0,0,0]]`, `sticky = [false,false,false]`.
- **`f122` (`PL17#` closed!):** same glue/red/fill, `v = [[0,1,-1],[0,0,0],[0,2,0],[1,1,0]]`, `sticky = [true,true,false]`.

## Code Modified / Added (`From_Pingu/chain_starting_engines/code/hook_pl17/join/A/sjs/src/bin/`)

- `rear.rs` — switched bridge search from DFS (`stack.pop`) to BFS (`VecDeque::pop_front`, `guard=8000`, `sets=40`).
- `hook_f124.rs` — targeted `hook` front-hooker for `f124`, `f127`, `f122`.
- `hook_c4w1.rs` — front-hooker for adapted flat 3+1 `chain_4_w1_PL14-18_b13` (8 orientations × 3 phase alignments).
- `repair17.rs` — targeted SA repair tool (`ALLREAR=1` and `FRONT=1` modes).

## High-Value Next Steps for `PL16` / `PL15`

1. **Finish `rx17_add2` for `LIMIT=16` `EXTRA=2..3 TRIES=24..32` on ALL 27,618 shapes!** We only scanned 6,422 / 27,618 shapes (23%) at `LIMIT=17` and hit a 100%-working `PL17-28` machine on the first pass. Running the exact same `rear pure EXTRA=2..3 TRIES=32 ADD=2` search at `LIMIT=16` (with `fm987,fm987m,v2,v2m` and sharded shape ranges) is the single highest-probability path to **`PL16`**.
2. **`2+2` chains (`new_13_straight`, `new_11`, `chain_1`, `chain_2`, `new_3`):** A `2+2` tail only requires carrying **2 `P3` pistons** on the rear engine instead of 3 (`v2m c3` = `12 + 2 + 1 = 15`!).
3. **Normal block-update start (`import`)** for `pl17-28_pat7_f124_v2m_L12_b271` and `pl17_exact_diet_e48m_f122_fm987m_L10_b239`, plus testing in-game.
