# Pattern: `engine + N-layer backward chain + engine` (5.333 b/s = 4 in 15)

Simulator only (`huge/tr` and `target/release/fly`), nothing tested in the game.
PL notation: `PL16` = 16 or more, `PL20-24` = inclusive range, `PL20-21.24-25` = ranges run (gaps not run unless listed under breaks).

## 1. Components (origins & standalone PL)

| Component | Blocks | Standalone PL | Cycle / Speed | Source / Role |
|---|---:|---|---|---|
| `fm987` (and mirrored `fm987m`) | 45 | `PL16.17.20.25.30` (15 breaks) | 4 in 15 (5.333 b/s) | Front engine in `a2`/`a0`/`b1` (+3 added blocks = 48); rear engine in `b1` (`fm987m`, +3 contact blocks = 48). Starts with 3 ordered `update`s: `(0,1,3)`, `(1,1,2)`, `(0,3,0)`. |
| `v2` (and mirrored `v2m`) | 45 | `PL16.17.20.25.30` (15 breaks) | 4 in 15 (5.333 b/s) | Rear engine in `a2` (`v2`, +6 blocks = 51) and `a0` (`v2m`, +5 blocks = 50). Same 4-segment loads `[13, 16, 16, 12]` and word timing as `fm987`. |
| Backward chain (`weak/w2`) | 12/layer (14 on L2) | Driven by front hook | 4 in 15 (5.333 b/s) | 24-layer chain (labels `2..25`) pulled by `fm987` in `From_Pingu/chains_hooked/engine_pulls_24_c.txt` (`PL16-25`, 15 breaks). Layers repeat every 5 by `Δ = (5, 5, -9)` (4 steps of `(1,1,-2)` and 1 of `(1,1,-1)`). |

- **Templates** (in `From_Pingu/chains_joined/restart/join/A/hook/closed/`):
  - `a2` (`N=3`, 144 blocks, `PL20-21.24-25`): `fm987` + 3 layers + `v2` (`From_Pingu/chains_hooked/engine_chain_engine_144.txt`).
  - `a0` (`N=5`, 167 blocks, `PL20-21.24-25`): `fm987` + 5 layers + `v2m`.
  - `b1` (`N=9`, 211 blocks, `PL18-19.24-25`): `fm987` + 9 layers + `fm987m`.

## 2. Construction rule for any `N` (`3 ≤ N ≤ 20`)

1. Keep the front engine (`engine`), `chain 1`, and `chain 2` `slot=250` identical.
2. Take chain layers `2..N+1` and their kicks from `weak/w2` (omit `slot=250` on layer 2 and `slot=300` on layer `N+1`).
3. Shift the template's rear engine and last-layer `slot=250` blocks by `orig(N+1) - orig(template_last)`.
4. **Mod-5 template & rear phase**:
   - `N ≡ 0 (mod 5)`: `closed/a0`, rear phase `0`
   - `N ≡ 1 (mod 5)`: `closed/a0`, rear phase `12` (−3 gt = −1 slot)
   - `N ≡ 2 (mod 5)`: **missing** (not found for `N=7,12,17` across templates `a0..a3, b0..b2`, rear phases `0,3,6,9,12`, `dz ∈ {-1,0,1}`, up to push limit 24)
   - `N ≡ 3 (mod 5)`: `closed/a2`, rear phase `0`
   - `N ≡ 4 (mod 5)`: `closed/b1`, rear phase `0`
5. **Parity (glue) rule**: honey and slime alternate per layer, and all 3 rear engines expect a `honey_block` tail layer.
   - Odd `N`: keep chain glue as-is (`swap_chain_glue = False`).
   - Even `N`: swap `honey_block` ↔ `slime_block` on chain layers `2..N+1` only (`swap_chain_glue = True`).

## 3. Block count & verified push limits (900 gt, all blocks 4 in 15)

- `a2` family (`N ≡ 3 mod 5`): `B(N) = 144 + 12(N - 3)`, max stroke `20`, breaks at `19` and `26` (`25` breaks in constructed order for `N ≥ 8`).
- `b1` family (`N ≡ 4 mod 5`): `B(N) = 151 + 12(N - 4)`, max stroke `18`, breaks at `17` and `26` (`25` breaks in constructed order for `N ≥ 14`; original `b1.kicks` passes `PL25`).
- `a0` family (`N ≡ 0 mod 5`): `B(N) = 167 + 12(N - 5)`, max stroke `20`, breaks at `19` and `26` (`25` breaks in constructed order for `N ≥ 10`).
- `a0` family (`N ≡ 1 mod 5`, phase `12`): `B(N) = 179 + 12(N - 6)`, max stroke `20`, breaks at `19` and `25–26`.

| N | Template | Phase | Swap glue | Blocks | Biggest | PL (ok) | Breaks |
|---:|---|---:|---|---:|---:|---|---|
| 3 | `a2` | 0 | No | 144 | 20 | `20-21.24-25` | 19, 26 |
| 4 | `b1` | 0 | Yes | 151 | 18 | `18-19.24-25` | 17, 26 |
| 5 | `a0` | 0 | No | 167 | 20 | `20-21.24-25` | 19, 26 |
| 6 | `a0` | 12 | Yes | 179 | 20 | `20-21.24` | 19, 25–26 |
| 7 | — | — | — | — | — | not found | — |
| 8 | `a2` | 0 | Yes | 204 | 20 | `20-21.24` | 19, 25–26 |
| 9 | `b1` | 0 | No | 211 | 18 | `18-19.24` | 17, 25–26 |
| 10 | `a0` | 0 | Yes | 227 | 20 | `20-21.24` | 19, 25–26 |
| 11 | `a0` | 12 | No | 239 | 20 | `20-21.24` | 19, 25–26 |
| 12 | — | — | — | — | — | not found | — |
| 13 | `a2` | 0 | No | 264 | 20 | `20-21.24` | 19, 25–26 |
| 14 | `b1` | 0 | Yes | 271 | 18 | `18-19.24` | 17, 25–26 |
| 15 | `a0` | 0 | No | 287 | 20 | `20-21.24` | 19, 25–26 |
| 16 | `a0` | 12 | Yes | 299 | 20 | `20-21.24` | 19, 25–26 |
| 17 | — | — | — | — | — | not found | — |
| 18 | `a2` | 0 | Yes | 324 | 20 | `20-21.24` | 19, 25–26 |
| 19 | `b1` | 0 | No | 331 | 18 | `18-19.24` | 17, 25–26 |
| 20 | `a0` | 0 | Yes | 347 | 20 | `20-21.24` | 19, 25–26 |

*Note: kick queue order affects the upper PL (`PL25`); original `closed/b1` passes `PL25` (900 gt, max stroke 18), while constructor order breaks at tick 568 (max stroke 25).*

## 4. Starts (normal `update` vs `.kicks`)

- **2-engine-only `update` triggers** (no chain updates): fail for all delays `d ∈ [-15, 15]` on `a2` (`phase=0` and `phase=12`) and `b1` (`phase=0`); the front engine flies off alone with 48 blocks.
- **Single-tick pure-`update` starts** (every scheduled piston powered at rest):
  - `N=3` (`a2`): `phase=6` (10 updates) and `phase=12` (7 updates; minimal 4 updates: `(4,3,5)` front, `(4,6,-6)` rear, `(2,1,-3)` & `(3,4,-3)` chain).
  - `N=4` (`b1`): `phase=9` (9 updates) and `phase=12` (7 updates).
  - `N=5` (`a0`): `phase=12` (9 updates).
  - `N ≥ 6`: none at a single tick boundary (requires `.kicks` or staggered updates).
