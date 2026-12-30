# Session Report — Chains, Joins, Forks & `chain_tracted` (2026-12-30)

**Simulator only** (`jsim` / `huge/tr`). Nothing tested in the game.
PL notation: `PL12` = 12+, `PL12#` = exactly 12, `PL13-30` = inclusive range, `PL20-21.24` = ranges run (gaps not run unless listed under breaks).
All machines run at **4 in 15 gt (5.333 b/s)** unless noted otherwise.

## Contents

- `chains_litematic/` — 7 source backward chains from samnrad (`chain_0,1,2,4,7,9` `PL12#`; `chain_yours` 3+1 `PL12-37`).
- `chains_started/` — `.txt`/`.kicks` for the 7 source chains.
- `chains_joined/` — 6 working `PL12#` chain-to-chain joins (`join_1_to_2_20`, `join_2_to_1_20`, `straight0_to_diagonal_{up,down}`, `straight_to_diagonal_down`, `diagonal_down_to_straight`), `NOTES.md`, `ENGINE_CHAIN_ENGINE_PATTERN.md`, and `HANDOVER_*.md`.
- `chains_joined/new_chains/` — 4 standalone new `PL12#` repeating chains (`new_15_diagonal_up`, `new_3_diagonal_down`, `new_11_diagonal_down`, `new_13_straight`).
- `chains_hooked/` — `engine_pulls_24_{a,b,c}` (`PL16-18.20.22`, tail stalls 12 gt/layer) and `engine_chain_engine_144` (`N=3`, `PL20-21.24-25`).
- `chain_tracted/` — **26 verified closed `engine + N-layer backward chain + engine` machines** covering **18/18 lengths `N = 3..20`** (900 gt, every block 4 in 15):
  - Best PL: `PL18` (`b1`/`diet_b` family, `N ≡ 4 mod 5`: `4, 9, 14, 19`).
  - Others: `PL20` (`a2`/`diet_a` for `N ≡ 3`, `a0` for `N ≡ 0,1`, `b0` ph=6 for `N ≡ 2`).
  - See `chain_tracted/README.md` for the full table.
- `chains_branch/` — finished 3+1 forks (`branch_{32,85}` and separating `fork_apart_{416,long}`, all `PL17-19`) and `HANDOVER_branch.md` (negative 2+2 `PL12#` fork results, incl. `once_fixed` and `GLASS=1` runs).

## Key Limits & Gaps
- **Starts:** closed machines with `N ≥ 6` need `.kicks` (or staggered updates). Single-tick pure-`update` starts work for `N=3,4,5` only; 2-engine-only `update` triggers fail for all delays.
- **Not found:** closed `engine + chain + engine` below `PL18`, small non-engine tail cap, or working 2+2 `PL12#` fork.
- **Code/scripts** moved to `../Chains_work_code/` (or see the git repository).
