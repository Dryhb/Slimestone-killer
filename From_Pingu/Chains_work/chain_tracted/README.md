# `chain_tracted`: `engine + N-layer backward chain + engine` (5.333 b/s = 4 in 15)

Simulator only (`huge/tr`), nothing tested in the game.
All `.litematic` files use Version 7 NBT with full metadata and `extended: "false"` on all pistons.

## Exported machines (18/18 lengths for `N = 3..20`)

Each machine has `.litematic`, `.txt` (blocks at rest, min corner `(0,0,0)`), and `.kicks` (tick-0 piston events).
All verified for **900 gt**, every block moving 4 in 15 (5.333 b/s).

| File prefix | N | Template | Rear phase | Swap chain glue | Blocks | Kicks | Biggest | PL (ok) | Breaks |
|---|---:|---|---:|---|---:|---:|---:|---|---|
| `chain_tracted_N03_a2_PL20` | 3 | `closed/a2` | 0 | No | 144 | 9 | 20 | `PL20-21.24-25` | 19, 26 |
| `chain_tracted_N03_diet_a_PL20` | 3 | `closed/diet_a` | 0 | No | 136 | 9 | 20 | `PL20-21.24` | 19, 25–26 |
| `chain_tracted_N04_b1_PL18` | 4 | `closed/b1` | 0 | Yes | 151 | 10 | 18 | `PL18-19.24-25` | 17, 26 |
| `chain_tracted_N04_diet_b_PL18` | 4 | `closed/diet_b` | 0 | Yes | 147 | 10 | 18 | `PL18-21` | 17, 24–26 |
| `chain_tracted_N05_a0_PL20` | 5 | `closed/a0` | 0 | No | 167 | 9 | 20 | `PL20-21.24-25` | 19, 26 |
| `chain_tracted_N06_a0_PL20` | 6 | `closed/a0` | 12 | Yes | 179 | 11 | 20 | `PL20-21.24` | 19, 25–26 |
| `chain_tracted_N07_b0_PL20` | 7 | `closed/b0` | 6 | No | 188 | 13 | 20 | `PL20-24` | 19, 25–26 |
| `chain_tracted_N08_a2_PL20` | 8 | `closed/a2` | 0 | Yes | 204 | 13 | 20 | `PL20-21.24` | 19, 25–26 |
| `chain_tracted_N08_diet_a_PL20` | 8 | `closed/diet_a` | 0 | Yes | 196 | 13 | 20 | `PL20-21.24` | 19, 25–26 |
| `chain_tracted_N09_b1_PL18` | 9 | `closed/b1` | 0 | No | 211 | 14 | 18 | `PL18-19.24` | 17, 25–26 |
| `chain_tracted_N09_diet_b_PL18` | 9 | `closed/diet_b` | 0 | No | 207 | 14 | 18 | `PL18-21` | 17, 24–26 |
| `chain_tracted_N10_a0_PL20` | 10 | `closed/a0` | 0 | Yes | 227 | 13 | 20 | `PL20-21.24` | 19, 25–26 |
| `chain_tracted_N11_a0_PL20` | 11 | `closed/a0` | 12 | No | 239 | 15 | 20 | `PL20-21.24` | 19, 25–26 |
| `chain_tracted_N12_b0_PL20` | 12 | `closed/b0` | 6 | Yes | 248 | 17 | 20 | `PL20-24` | 19, 25–26 |
| `chain_tracted_N13_a2_PL20` | 13 | `closed/a2` | 0 | No | 264 | 17 | 20 | `PL20-21.24` | 19, 25–26 |
| `chain_tracted_N13_diet_a_PL20` | 13 | `closed/diet_a` | 0 | No | 256 | 17 | 20 | `PL20-21.24` | 19, 25–26 |
| `chain_tracted_N14_b1_PL18` | 14 | `closed/b1` | 0 | Yes | 271 | 18 | 18 | `PL18-19.24` | 17, 25–26 |
| `chain_tracted_N14_diet_b_PL18` | 14 | `closed/diet_b` | 0 | Yes | 267 | 18 | 18 | `PL18-21` | 17, 24–26 |
| `chain_tracted_N15_a0_PL20` | 15 | `closed/a0` | 0 | No | 287 | 17 | 20 | `PL20-21.24` | 19, 25–26 |
| `chain_tracted_N16_a0_PL20` | 16 | `closed/a0` | 12 | Yes | 299 | 19 | 20 | `PL20-21.24` | 19, 25–26 |
| `chain_tracted_N17_b0_PL20` | 17 | `closed/b0` | 6 | No | 308 | 21 | 20 | `PL20-24` | 19, 25–26 |
| `chain_tracted_N18_a2_PL20` | 18 | `closed/a2` | 0 | Yes | 324 | 21 | 20 | `PL20-21.24` | 19, 25–26 |
| `chain_tracted_N18_diet_a_PL20` | 18 | `closed/diet_a` | 0 | Yes | 316 | 21 | 20 | `PL20-21.24` | 19, 25–26 |
| `chain_tracted_N19_b1_PL18` | 19 | `closed/b1` | 0 | No | 331 | 22 | 18 | `PL18-19.24` | 17, 25–26 |
| `chain_tracted_N19_diet_b_PL18` | 19 | `closed/diet_b` | 0 | No | 327 | 22 | 18 | `PL18-21` | 17, 24–26 |
| `chain_tracted_N20_a0_PL20` | 20 | `closed/a0` | 0 | Yes | 347 | 21 | 20 | `PL20-21.24` | 19, 25–26 |

All `N = 3..20` lengths are now filled using `weak/w2`.
For `N ≡ 2 mod 5` (`N = 7, 12, 17`), `a0`/`a1` (`ph=9`, `191/251/311b`) and `a2` (`ph=3`, `192/252/312b`) also pass `PL20-24` for 900 gt; `b0` (`ph=6`, `188/248/308b`) is exported as the lightest.
`weak/w0` (`339b`, `22k`, standalone `PL16-26` to end=379) and `weak/w1` (`339b`, `21k`, standalone `PL16-26` to end=364) produced 0 hits when directly paired with `closed/*` rear templates at `dx=dy=dz=0` (different chain-layer step/shape from `w2`).

## Pattern & Origins
- Full details: `../chains_joined/ENGINE_CHAIN_ENGINE_PATTERN.md`.
- Front engine: `fm987` (45b, standalone `PL16.17.20.25.30`, 15 breaks) + 3 added blocks = 48b.
- Rear engine: `v2` (`a2`, +6b = 51b), `v2m` (`a0`, +5b = 50b), `fm987m` (`b1`, +3b = 48b); all standalone `PL16.17.20.25.30`.
- Chain: `weak/w2` (`engine_pulls_24_c`, 12b/layer, repeats every 5 layers by `Δ = (5,5,-9)`).
- Even `N` swaps honey↔slime on chain layers `2..N+1` only.
- Kick queue order affects `PL25` (original `closed/b1` passes `PL25` for 900 gt; constructed order breaks at tick 568).

## Starts
- 2-engine-only `update`s (no chain updates) fail for all delays `d ∈ [-15, 15]`.
- Single-tick pure-`update` starts exist only for `N=3` (`phase=6,12`), `N=4` (`phase=9,12`), and `N=5` (`phase=12`); `N ≥ 6` need `.kicks` (or staggered updates).
