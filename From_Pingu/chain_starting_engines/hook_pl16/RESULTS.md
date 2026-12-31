# Researcher B Results: Breaking `PL17` Down to **`PL16-28`** Closed `engine + chain + engine` (4 in 15 = 5.333 b/s)

> **Simulator only.** Everything was verified in `huge/target/release/tr` (compiled directly against `big/jsim`; `small/jsim/src` and `big/jsim/src` are byte-identical). Nothing was tested in the game.

## Breakthrough Summary

We broke **`PL17` -> `PL16`** — and achieved our widest, lightest sub-`PL18` closed `engine + chain + engine` machine yet — by scanning `EXTRA=2 TRIES=24` at `LIMIT=16`:

1. **Champion — `pl16-28_e48_f178_v2_L9_b224` (`PL16-28`, 224 blocks!):**
   - `e48` (front, `PL15` engine! Only 1 added Redstone + 2 blocks on L1) + **9 layers** of newly discovered body **`f178`** (size 10, `d=[-2,-1,-1]`, `fill=[[1,1,2]]`, `sticky=[false,false,false]`, `order=1`) + `v2` (rear, **only 1 added Slime block** `([4,3,-1], Slime)` + 1 Glass on last layer!).
   - **Exact verified range (`900 gt`, `t=30..900`, all 224 blocks exact `4 in 15`, `bw=0`, `max_stroke=16`): `PL16-28`** (breaks at `15` and `29`).
   - Only 12 `P3` chain pistons have a 1-cycle startup transient during `t=0..15` (`c1 == c2` for all 224 blocks from `t=15` onward).
   - **Beats `closed/b1` (`PL18-24`, 211b) by −2 low / +4 high**, and is **15 blocks lighter** than `diet_pl17` (239b) and **47 blocks lighter** than `pl17-28_pat7_f124_v2m_L12_b271` (271b)!
   - Sister with `fm987` rear: `pl16-28_e48_f178_fm987_L9_b224` (224b, **`PL16-28`**, breaks at `15` and `29`).
2. **Mod-10 Lengthening Verified (`+10` layers, `d10 = (-20, -10, -18)` keeping honey/slime parity):**
   - `pl16-28_e48_f178_v2_L19_b364` (**19L / 364b**): **`PL16-28`**, 900 gt (`t>=30`, `bw=0`, `max_stroke=16`, breaks at `15` and `29`).
3. **Pure (`mixed=0`) Resting `e48_q3` Starts from the Middle Chain (0 engine kicks, 0 added blocks!):**
   - `r0_L19_starts_e48_q3_I` (`pl16-28_e48_f178_v2_L19_b364` + `e48_q3 [I]` at `(-26, -7, -21)`): **`PL16-28`** (`c=OK`, `e=OK`, **`mixed=0`** across `16, 17, 18, 22, 26, 27, 28`; breaks at `15` and `29`; 180 gt).
   - `r0_L19_starts_e48_q3_I_alt` (at `(-28, -8, -22)`): **`PL16-26`** (`c=OK`, `e=OK`, **`mixed=0`**; `e` breaks at `27`, `c` breaks at `15`; 180 gt).

## Saved Verified Files (`From_Pingu/chain_starting_engines/hook_pl16/`)

All files below have `.txt`, `.kicks`, and `.layers`.

| File prefix | Front + Chain + Rear | Layers | Blocks | Verified PL (breaks below / above) | Transient | Max stroke | Window |
|---|---|---:|---:|---|---|---:|---|
| **`pl16-28_e48_f178_v2_L9_b224`** | `e48` + `f178` + `v2` | 9 | **224** | **`PL16-28`** (15 / 29) | 12 `P3` @ `t=0..15` (`c1==c2`) | **16** | 900 gt |
| `pl16-28_e48_f178_fm987_L9_b224` | `e48` + `f178` + `fm987` | 9 | 224 | **`PL16-28`** (15 / 29) | 12 `P3` @ `t=0..15` (`c1==c2`) | **16** | 900 gt |
| **`pl16-28_e48_f178_v2_L19_b364`** | `e48` + `f178` + `v2` | 19 | 364 | **`PL16-28`** (15 / 29) | 12 `P3` @ `t=0..15` (`c1==c2`) | **16** | 900 gt |
| **`r0_L19_starts_e48_q3_I`** | `L19` + resting `e48_q3 [I]` | 19 | 412 | **`PL16-28`** (15 / 29), **`mixed=0`** | `e48` starts from chain | **16** | 180 gt |
| `r0_L19_starts_e48_q3_I_alt` | `L19` + resting `e48_q3 [I]` | 19 | 412 | **`PL16-26`** (15 / 27), **`mixed=0`** | `e48` starts from chain | **16** | 180 gt |

## Search Summary (What Passed vs What Did Not)

*(All runs executed on cores 6-11 via `From_Pingu/chain_starting_engines/code/hook_pl17/join/A/sjs/src/bin/pure_pl16.rs`.)*

| Stage | Scope | Bodies / Families | Rear result (`LIMIT=16`) |
|---|---|---:|---|
| `EXTRA=0, TRIES=24` | **27,618 / 27,618** (100%) | 22 / 22 | Combined with `EXTRA=1` below |
| `EXTRA=1, TRIES=24` | **27,618 / 27,618** (100%) | 429 / 207 (185 chains) | `ADD=1` (all 8 engs, 111k jobs): best `t=12`. `ADD=2` (`fm987/v2`, 55.5k jobs): best `t=12`. |
| **`EXTRA=2, TRIES=24` (half 1)** | `0..13,809` / 27,618 (50%) | **1,472 / 457** (509 chains) | **`ADD=2` (`fm987/v2`, 126.9k/152.7k jobs): HIT! 44 `t=48 who=0` rear hooks on `f176` & `f178`** (only 1 added Slime block!). Verified `16..20: OK(b16, bw=0)`, `15: X`. |
| `hook_f124` (`USE_F176=1`, all 8) | `f176, f178, f176b` | 3 bodies | **HIT! `e48 + f178` (`t=120 who=0`, 1 added R + 2 L1 blocks, `PL16–18+`).** |
| `rear` `LIMIT=16 ADD=2 MORE=1` | `hf176_16/h0` × `fm987/v2` | 600 jobs | **HIT in `638ms`! 111 `t=120 who=0` closures (`PL16-28`, 224b)!** |

*(Note: we stopped before scanning `EXTRA=2` half 2 `13,809..27,618` once `PL16-28` was fully discovered, lengthened, and verified with `e48_q3` startup. `diet` could not run directly on `r0` because `diet.rs` learns `mv` from `t=0..15` instead of `t=15..30`.)*

## Body Definition of `f178` (and sister `f176`)

Template `"4"` (`m4.txt`, size 10 = 7 glue + 2 redstone + 1 glass, `d = [-2, -1, -1]`, `d5 = (-10, -5, -9)`):
- **`f178` (`PL16-28` closed!):** `glue = [[0,0,0],[0,2,0],[1,0,0],[1,1,0],[1,1,1],[1,2,0],[2,2,0]]`, `red = [[0,3,0],[1,0,-1]]`, `fill = [[1,1,2]]`, `v = [[0,1,-1],[1,1,0],[0,2,0],[0,0,0]]`, `sticky = [false,false,false]`, `order = 1`.
- **`f176` (`PL16-20+` rear hook):** same glue/red, `fill = [[2,2,-1]]`, `v = [[0,1,-1],[0,2,0],[1,1,0],[0,0,0]]`, `sticky = [true,false,true]`, `order = 0`.
