# Researcher B Results: Dedicated `PL15` Search (4 in 15 = 5.333 b/s)

> **Simulator only.** Everything was verified in `huge/target/release/tr` (compiled directly against `big/jsim`; `small/jsim/src` and `big/jsim/src` are byte-identical). Nothing was tested in the game.

## Summary

1. **`PL15` front hook (`e48`/`e48m` + 3+1 chain) — BREAKTHROUGH!**
   - Previous ceiling in `HANDOVER_join.md`: `24 gt`.
   - New verified result: **5 working `PL15` front hooks** (24 layers, 364 blocks, **only 1 added Slime block on `e48`/`e48m` + 2 blocks on L1**), keeping `e48`/`e48m` unharmed through 210 gt and front chain layers exact `4 in 15` through 150 gt (`bw=0`, `max_stroke=15`):
     - **`front_pl15_e48_h0`** & **`front_pl15_e48_h1`** (`e48m` + 24L `4 step [-2,0,-1] pushes [1,0,1][2,1,0][2,0,0]`, size 9): **`PL15-28`** (breaks at **`14` and `29`**).
     - **`front_pl15_e48_h2`**, **`h3`** (`e48` + 24L `4 step [2,0,-1] pushes [-2,1,0][-1,0,1][-2,0,0]`, size 9) & **`h4`** (`e48m` + 24L `4 step [-2,0,-1] pushes [2,1,0][1,0,1][2,0,0]`, size 9): **`PL15-26`** (breaks at **`14` and `27`**).
2. **`PL15` closed machine (`engine + chain + engine` or `engine + chain + cap`) — NOT FOUND within exhaustive 3+1 search:**
   - Scanned **100% of all 27,618 body shapes** at `LIMIT=15` (`EXTRA=0, 1, 2`, `TRIES=24`) → **3,431 working `PL15` bodies across 1,177 families**.
   - Single-segment `rear` (`e48/e48m`) peaked at **`t=12`** (matches weight math: `e48` segment loads are `[c0: 15, c1: 14, c2: 14, c3: 15]`, so putting 3 chain `P3` pistons on one segment gives `14 + 3 = 17 > 15`).
   - Multi-segment `rear_split15` (`e48/e48m` splitting the 3 `P3` pistons across `c0..c3`, 958 placements on `h0..h4`) peaked at **`t=9`**.
   - Non-engine tail `cap @ PL15` (`ADD=5` and `ADD=7` on `h0, h2, h4`, and `ADD=5` on 12 `pure` chains): **`designs 0`**.

## Saved Verified `PL15` Front Hooks (`From_Pingu/chain_starting_engines/hook_pl15/`)

All files below have `.txt`, `.kicks`, and `.layers`.

| File prefix | Engine + Chain (size 9) | Blocks (24L) | Verified PL (breaks below / above) | Max stroke | Engine 210 gt | Front chain 150 gt |
|---|---|---:|---|---:|---|---|
| **`front_pl15_e48_h0`** | `e48m` (r=4) + `f94` (`1` S added) | 364 | **`PL15-28`** (14 / 29) | **15** | OK (`bw=0`) | OK (`bw=0`) |
| **`front_pl15_e48_h1`** | `e48m` (r=4) + `f94` (`1` S added) | 364 | **`PL15-28`** (14 / 29) | **15** | OK (`bw=0`) | OK (`bw=0`) |
| `front_pl15_e48_h2` | `e48` (r=4) + `f195` (`1` S added) | 364 | **`PL15-26`** (14 / 27) | **15** | OK (`bw=0`) | OK (`bw=0`) |
| `front_pl15_e48_h3` | `e48` (r=4) + `f195` (`1` S added) | 364 | **`PL15-26`** (14 / 27) | **15** | OK (`bw=0`) | OK (`bw=0`) |
| `front_pl15_e48_h4` | `e48m` (r=4) + `f97` (`1` S added) | 364 | **`PL15-26`** (14 / 27) | **15** | OK (`bw=0`) | OK (`bw=0`) |

## Full `PL15` Search Matrix (All Runs on Cores 6–11)

| Stage | Scope | Bodies / Families | Result (`LIMIT=15`) |
|---|---|---:|---|
| `hook_f124` on `f176/f178/f176b` & `f124/f127/f122` | 6 bodies × `e48,e48m` | 6 | Front best **`t=27`** (`e48m`, size 10). |
| `pure_pl16 scan` `EXTRA=0, TRIES=24` | **27,618 / 27,618** (100%) | 18 / 16 | Combined into `pl15_e01.txt` below. |
| `pure_pl16 scan` `EXTRA=1, TRIES=24` | **27,618 / 27,618** (100%) | 417 / 199 | **435 bodies / 199 families** total in `pl15_e01.txt`. |
| **`hook_pl15` on `pl15_e01.txt` (`e48,e48m`, `ADD=3`)** | 622 / 1,194 jobs (`1.24M` runs) | 199 fams | **HIT! 5 `t=120 who=0` front hooks (`PL15-28` & `PL15-26`)!** |
| `pure_pl16 rear` on `pl15_e01.txt` (`e48,e48m`, `ADD=2`) | 199 fams | 199 fams | Best **`t=12`** (who=1). |
| `rear` on `h15_e01/h0..h4` (`e48,e48m`, `ADD=3 MORE=1`) | 1,500 jobs | 5 fronts | `places 0`. |
| `rear_split15` (multi-segment `e48/e48m`, all 5 phases) | 1,900 jobs / 958 places | 5 fronts | Best **`t=9`** (0.30s). |
| `cap @ PL15` (`ADD=5` and `ADD=7`) on `h0, h2, h4` | `layers 3..6` | 3 fronts | `designs 0`. |
| `pure_pl16 scan` `EXTRA=2, TRIES=24` (half 1) | `0..13,809` / 27,618 (50%) | **1,681 / 543** (415 chains) | `rear e48,e48m ADD=2` (62,250 jobs): best **`t=12`** (who=1). |
| `pure_pl16 scan` `EXTRA=2, TRIES=24` (half 2) | `13,809..27,618` / 27,618 (50%) | **1,315 / 419** (290 chains) | `rear e48,e48m ADD=2` (43,500 jobs): best **`t=9`** (who=2). |
| `cap @ PL15` (`ADD=5`) on `pure` | 12 chains | 12 | `designs 0`. |

## Why `PL15` Closure Is Hard for `3+1` (and Best Path Forward)

- `e48` is already right at its `PL15` ceiling (`[15, 14, 14, 15]`). A `3+1` tail needs **3 `P3` pistons** carried in the same slot `q=4`, so any single-segment `e48` rear hits `14 + 3 = 17 > 15`.
- **Two realistic paths left to close `PL15`:**
  1. **A `2+2` chain** (`new_13_straight`, `new_11`, `chain_1`, `chain_2`, `new_3`): the tail only drops 2 `P3` pistons instead of 3 — still tight on `e48` (`14 + 2 = 16`), so it requires splitting 1 `P3` onto `c1` (`14+1=15`) and 1 `P3` onto `c2` (`14+1=15`), OR a **`PL15` engine with a segment of load ≤ 12–13**.
  2. **A `cap` with a custom 2-pull / 3-pull geometry** (or a **new `PL15` engine** designed with a light rear-facing segment of load ≤ 12, matching `v2 c3` at `PL16`!).
