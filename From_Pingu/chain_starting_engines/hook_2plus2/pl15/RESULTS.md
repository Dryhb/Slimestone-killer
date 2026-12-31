# Dedicated `PL15` (`e48` / `e48m`) Search on Adapted `2+2` Chains

> **Simulator only.** All checks ran in `big/jsim` and were cross-checked independently in `huge/target/release/tr`. Nothing has been tested in the game.

## Bottom Line

**No `PL15` rear hook, front hook, or closed machine passed ≥ 10 full cycles yet.** However, we confirmed that **split-segment `e48m` (`c1` + `c2`) rear hooking on `new_13_straight_w1` (`PL14-40` flat `2+2`) IS strictly weight-feasible at `PL15`** (`max_st = 15, bw = 0`, `3` real mixed engine+chain strokes, `90/91` watched blocks moving `4/4` in cycle 0) — blocked by a `t=0` neighbor/retraction update on `[16,0,15] P3` rather than push limit.

## 1. Diagnosis of Prior `rear_new13_pl15/` Files (`tr`, `PL=15`)

- `r0_e48_c2` (`402b, t=30, mst=15`): **not actually rear-hooked** — `e48` sat behind unhooked open tail layer `c26` (`c25: 13/13` for 2 cycles, `c26: 14/16 -> 12/16 -> 0/16`, `e48: 48/48`).
- `r7_e48_c1` (`349b, mst=15, bw=0`): genuinely hooked (`rear=48/48, ch_last=12/13` in cycle 0, missing only `[22,0,4] P3`).
- `r1..r6` (`e48`/`e48m c3`): `rear=48/48`, `ch_last=12/14–13/15`, `mst=15, bw=0`.

## 2. Priority 1 — `PL15` `e48` / `e48m` Rear Hooks

### A. Single-segment `rear.rs` sweep (`LIMIT=15`, `ADD=3, MAX_ADD=6, UNTIL_EVO=120`)

| Chain | Best `t` (`big/jsim`) | `mst` | Engine / seg | Notes |
|---|---:|---:|---|---|
| `new_13_straight_w1_PL14-40_b13` | **`t=24`** | 15 | `e48 c3 (r=0)` | `add_e=[], add_m=1` piston (`[18,3,11]`); `c1` reached `t=21` (`add_e=[], add_m=[]`) |
| `chain_9_exact_15_PL15#_b15` | **`t=24`** | 15 | `e48 c3 (r=0)` | `add_e=[], add_m=[]`, `kn=4, dm=1` |
| `new_11_diagonal_down_w1_PL14-38_b13` | `t=21` | 15 | `e48/e48m c3 (r=0)` | `add_e=[], add_m=[]`; `c0` reached `t=21`, `c1` `t=18` |
| `chain_2_w1_PL14-27_b13` | `t=15` | 15 | `e48/e48m c1 (r=4)` | Only 2 single-segment placements found |
| `new_3_diagonal_down_w1_PL13-26_b13` | — | — | — | 0 seeds (6 places) |
| `chain_1_w1_PL14-23_b13` | — | — | — | 0 seeds (2 places) |
| `new_15_diagonal_up_exact_15_PL15#_b15` | — | — | — | 0 seeds (413 places) |
| `chain_0_exact_15_PL15#_b15` | — | — | — | 0 seeds (150 places) |
| `chain_7_exact_15_PL15#_b15` | — | — | — | 0 seeds (152 places) |

### B. Split-segment `pl15_split.rs` (`MODE=rear`, `LIMIT=15`, `touch_bad` removed, `c1+c2` allowed, `strip_m` allowed)

| Chain | Best reached | `mst` | Saved TOP0 (`pl15/`) | `tr` verification (`PL=15`) |
|---|---|---:|---|---|
| **`new_13_straight_w1_PL14-40_b13`** | `t=14, bad=1` (28 seeds) | **15** | `dbg_r13/top0_rear_e48m_m16_PL15` (`273b`) | **`90/91` (`77/78` core), `bw=0`, 3 REAL mixed strokes**: `t=6` `10+1=11`, `t=9` `11+1=12`, **`t=9 c1 14+1=15`!** Only `[16,0,15] P3` misses `t=0` retraction (moves `1/4`). |
| `new_11_diagonal_down_w1_PL14-38_b13` | `t=14, bad=1` (14 seeds) | 15 | — | — |
| `chain_9_exact_15_PL15#_b15` | `t=14, bad=1` (12 seeds) | 15 | `dbg_r9/top0_rear_e48_m19_PL15` (`351b`) | `79/81` core, `bw=0`, 1 mixed stroke (`t=9` `14+1=15`). |
| `new_3_diagonal_down_w1_PL13-26_b13` | `t=14, bad=2` | 15 | — | — |
| `chain_1_w1_PL14-23_b13` | `t=14, bad=2` | 15 | — | — |
| `chain_2_w1_PL14-27_b13` | `t=14, bad=5` | 15 | — | — |

**PL sweep on `dbg_r13/top0_rear_e48m_m16_PL15` (`tr`, 45 gt):**
- `PL14`: `24/91 (m14, bw22)`
- `PL15`: `90/91 (m15, bw0)` → `35/91` → `1/91`
- `PL16–18`: **still `90/91 (m15, bw0)` in cycle 0** → `47/91` → `1/91` (proves the remaining `[16,0,15] P3` failure is an **update/retraction bug at `t=0`**, not a `PL15` weight violation!).

## 3. Priority 2 — `PL15` `e48` / `e48m` Front Hooks

- Single-segment `front.rs` (`LIMIT=15`): `new13` reached `t=9` (`e48/e48m c3`), `new11` `t=9`, `new3`/`chain2`/`chain1` had 0 places (`front_seam` empty at `PL15`).
- Split-segment `pl15_split.rs` (`MODE=front`, `LIMIT=15`, `c1+c2` allowed):
  - `new_3_diagonal_down_w1` (`Q2 dy=1`): `0` seeds (`6112` tested).
  - `new_13_straight_w1`: `t=14, bad=3, mst=15` (`21` seeds).
  - `new_11_diagonal_down_w1`: `t=14, bad=3, mst=15` (`10` seeds).
  - `chain_2_w1`: `t=14, bad=10, mst=15`.
  - `chain_1_w1`: `t=14, bad=1, mst=15` (`dbg_f1/top0_front_e48m_m10_PL15`, `301b`), **but `tr` confirmed `0` mixed strokes** (`78/80` core in cycle 0; `e48m` ran uncoupled while `l=9` seam carried `l=10` for 1 cycle).

## 4. Code

New binary: `From_Pingu/chain_starting_engines/code/hook_2plus2/src/bin/pl15_split.rs` (`MODE=rear|front`, `SAVE_TOP=1`, built offline with `taskset -c 0-5 cargo build --release --offline -j6 --bin pl15_split`).
