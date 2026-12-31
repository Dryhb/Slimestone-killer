# Chains: Pingu's datapack joined with our own findings (2026-12-28)

Sources: `From_Pingu/chains-datapack.zip` (read only, not run in the game), `docs/chain_4moves_back_001.litematic`, `4push_PL11.litematic`, `discord2/14_pushlimit.litematic`.

A chain is a row of equal layers. Every layer is moved only by its neighbours and rests one slot (3 gt) after the one before it. It is no engine: its two ends are open.
An engine is a chain whose last layer is also its first one: a ring.

## The chains
"Shift": how much further along the flight the next (later) layer sits, with all layers at rest.

| chain | moves | speed | next layer sits | shift | blocks per layer |
|---|---|---|---|---|---|
| `backward` | 2 in 9 | 4.44 b/s | behind | -1 | 8 |
| `sideways` | 2 in 9 | 4.44 | beside | +1 | 12 |
| `forward` | 2 in 9 | 4.44 | ahead | +2 | 11 |
| `backward3` | 3 in 12 | 5.0 | behind | -1 | 12 |
| **`backward4`** | **4 in 15** | **5.333** | behind | -1 | **12** |
| 14_pushlimit A and B | 4 in 15 | 5.333 | behind | -1 | 14 |
| 4push (PL11 at the front) | 4 pushes | 4.44 (4 in 18) | behind | -2 | 12 |

The last column is the largest stroke. Every push limit was run only for `backward4` (below); the others may not work above theirs.

Shift and blocks of the datapack are worked out from the files. Run in our engine: `backward4` (from the litematic), 14_pushlimit, 4push. The other three were not run.

## backward4 runs in our engine: 5.333 b/s, no stroke over 12
- **PL12-37**: nearly nothing moves at push limit 11 and it breaks at 38. In a chain of 85 layers the two layers at one loose end already differ at 30.
- One layer: 5 slime, 2 redstone, 1 glazed terracotta, 3 pistons that push, 1 sticky that pulls. No honey: the layers lie diagonally, so their slime never touches.
- The litematic is a picture taken while it runs (steps 2 2 2 2 1). It starts if four strokes per five layers are queued in this order: b, N1, s, a.
  `search/wave/wave_back_pull1_push3_pl12.txt` has the blocks, the `.kicks.txt` beside it the pistons in their order. An ordinary update is not enough, as `a` then refuses.
- It runs until the front layer, which nothing pulls, holds the others up. Pingu's own version has outside pistons there (`backward4/t060` and so on).
- **Every layer gets its 4 moves from 4 different layers, one each** (measured). Layer i is pushed by i-1 (piston b), pulled by i+1 (the sticky s), pushed by i+2 (a, through piston b of
  layer i-1) and by i+3 (N1, through the terracotta). A higher number rests later and sits further back.
- Three tricks that make it light:
  1. a piston pushes the next layer **through another piston** that waits in front of it;
  2. the sticky pulls with a **0-tick** pulse, so it stands still for one slot only;
  3. a terracotta plate takes a push without sticking to anything.

## The rule for closing a ring
With m moves per cycle a ring has m + 1 links, and **their shifts have to add up to m**. (Or 2 (m + 1) links and 2 m, and so on.)

| moves | links | with shifts -1, +1, +2 |
|---|---|---|
| 2 | 3 | -1 +1 +2: one backward, one sideways, one forward |
| 3 | 4 | -1 +1 +1 +2 |
| 4 | 5 | -1 -1 +2 +2 +2, or -1 +1 +1 +1 +2 |

So a chain that only goes backward never closes: five links of -1 make -5, and it has to be +4. That is the 9 blocks that `RING.md` calls "climb".

## What a closed 4-move ring should cost (an estimate, nothing is built)
- Five backward4 layers: 60 blocks. The shifts have to grow by 9 in all.
- At the very least one block per shift: 69 blocks, 13.8 per layer: **push limit 14**, if they spread evenly.
- At what Pingu's 2-move chains pay (8 to 12 and 11 blocks: 7 blocks for 5 shifts): 72 to 73 blocks, 14.5 per layer: **push limit 15**.
- Both are below our best engine over 5 b/s (PL16).
- That is for a ring of 5. **A much bigger ring can be lighter**: only its turns pay for the closing (dryhb's idea, see `IDEAS.md`).

## What did not work
- 4push at 15 gt: a row cannot fire while the piston that the row ahead just fired still comes in right in front of its glue. With even and odd rows that start in
  different lanes it makes one whole cycle at push limit 12, then the second row refuses to start again. At 18 gt it runs on its own.
- A 4push ring from our builder: 12 tries, the lightest push limit 23 on paper, none flies.
- Slime and honey in one segment for the builder: with no rule about glue at all it did not get lighter (16 to 19 against 15 to 18, 3 timings, 2 seeds each). So that is
  not where the weight is.

## Looking for chains by computer (`chainfind`)
All layers are equal, one slot later each, so one layer says everything, and one slot is enough to check: the pistons that rest fire, every other block moves exactly once.
**That alone is not enough.** These rules were missing at first, and nearly every layer that was "right on paper" stopped at once. All of them were found by comparing with the engine:
1. The power has to be there when the piston's turn comes, and it has to leave later in the same tick.
2. A piston only comes back in if something next to it tells it after its power left. Its own push cannot: the game marks it as out only afterwards.
3. A sticky updates its surroundings before it pulls. After the pull only the emptied cells do.
4. Pistons fire in the order in which things landed: the blocks of a stroke land in reverse order, and a piston that came back in lands as a block of its own.
5. Pistons that should not fire in this slot are told too when they land beside power. They must have been moved, or have lost their power, before their turn.
6. A piston asks at once whether it can push. If something straight ahead is still moving then, it is not queued at all.
7. A layer has to work twice in a row: some work only in every second slot.

With all rules the check accepts `backward4` and the 2-move forward chain. It is still not exact for the second slot, so the engine has the last word.

**How to run it.** The tools need a small change in the engine wrapper, so they are kept as a patch and tried on a copy of the project:

    . ./env.sh; mkdir -p /tmp/chains && cp -r engine jsim tools /tmp/chains/ && patch -d /tmp/chains -p1 < docs/update_tools.patch
    cargo build --release --offline -j6 --bin chainfind --bin chain --manifest-path /tmp/chains/tools/Cargo.toml --target-dir /tmp/chains/target
    search/wave/chainfind/find.sh /tmp/chains/target/release/chainfind 4 2 0 1 16 100 45 1 /tmp/chains/forward

The numbers: moves, shift, side step y and z, push limit, seconds to generate, seconds to walk, seed. Known good layers are in `search/wave/layers/`; `TEST="$(cat FILE)"` checks one.
Results so far and what to try next: `IDEAS.md`, part B.

## Session update (2026-12-30, simulator only)
Shareable litematics, `.txt`/`.kicks`, and docs are archived in `From_Pingu/Chains_work/` (code in `From_Pingu/Chains_work_code/`, both gitignored).

- **Source chains from samnrad** (4 in 15 = 5.333 b/s):
  - `0, 7, 9` (2+2, flat), `1, 2` (2+2, diagonal), `4` (3+1, flat): all **`PL12#`** (unwanted powered pushes of 13 blocks must be refused).
  - `yours` (3+1, diagonal, all-slime, same as `backward4`): **`PL12-37`** (breaks at 38; in 85 layers ends differ at 30).
- **6 working `PL12#` joins** (`chains_joined/`): `join_1_to_2_20`, `join_2_to_1_20`, `straight0_to_diagonal_{up,down}`, `straight_to_diagonal_down`, `diagonal_down_to_straight`.
- **4 new standalone `PL12#` 2+2 repeating chains** (`chains_joined/new_chains/`): `new_15_diagonal_up` (84b, 7L), `new_3_diagonal_down` (84b, 7L), `new_11_diagonal_down` (96b, 8L), `new_13_straight` (96b, 8L). "Diagonal up/down" describes layer stacking in Y per step along X; all fly straight along Z.
- **Hooked backward chain** (`chains_hooked/`): `engine_pulls_24_{a,b,c}` (`fm987`/`pat7` + 24L chain, **`PL16-18.20.22`**, 15 breaks; open tail stalls 12 gt/layer).
- **Closed `engine + N-layer backward chain + engine`** (`chain_tracted/`, **26 machines**, **18/18 lengths `N = 3..20`** verified 900 gt, every block 4 in 15):
  - Mod-5 pattern (layers repeat by `Δ = (5,5,-9)`; even `N` swaps honey↔slime on chain layers `2..N+1`):
    - `N ≡ 0 (mod 5)`: `a0`, phase `0`, **`PL20-21.24`** (`25` works at `N=5`)
    - `N ≡ 1 (mod 5)`: `a0`, phase `12`, **`PL20-21.24`**
    - `N ≡ 2 (mod 5)`: `b0`, phase `6`, **`PL20-24`** (`188/248/308b`)
    - `N ≡ 3 (mod 5)`: `a2`/`diet_a` (−8b), phase `0`, **`PL20-21.24`** (`25` works at `N=3`)
    - `N ≡ 4 (mod 5)`: `b1`/`diet_b` (−4b), phase `0`, **`PL18-19.24`** (`b1`, `25` works at `N=4,9` in original kick order) / **`PL18-21`** (`diet_b`)
  - Starts: standalone `fm987` & `v2` start with 3 ordered `update`s (`(0,1,3)`, `(1,1,2)`, `(0,3,0)`). Closed 2-engine-only `update`s fail for all delays `d ∈ [-15, 15]`. Single-tick pure-`update` starts work for `N=3` (`phase=6,12`; minimal 4 updates at `phase=12`), `N=4` (`phase=9,12`), and `N=5` (`phase=12`); `N ≥ 6` need `.kicks` (or staggered updates).
  - `w0` and `w1` (`pat7` hooks, standalone `PL16-26`) yielded 0 direct hits with existing `closed/*` rear templates. No closed machine below `PL18` or small non-engine tail cap found.
- **3+1 forks** (`chains_branch/`, finished): `branch_{32,85}` (`PL17-19`, side-by-side) and `fork_apart_{416,long}` (`PL17-19`, arms separate; cut B ok, cut A ≥5L behind turn leaves B running).
- **2+2 forks (`PL12#`, negative)**: 0 working forks across `forkit`, `forkb..e`, `CT=0`, `MIX=1`, `GLASS=1`, `EFREE=1` (slot-4 blocker: 24–26/39/99 blocks). Found and fixed 2 bugs in `once.rs` (`must` filter missing, `most` hardcoded to 12); `once_fixed.rs` passes 16/16 control and gives 0 passing arms without filler (`FILL=1` on `once_fixed` not yet run).

## Session update (2026-12-31, simulator only)
All files, reports, code, and 35 round-trip verified `.litematic` showcase exports are in `From_Pingu/chain_starting_engines/` (see `REPORT.md` and `showcase/README.md`).

- **1-update engine rest starts (`engines/CENSUS.md`)**: every 4-in-15 engine family has a quiet rest pose starting from 1 single block update — including PL15 `e48` (underneath & side), PL16 `fm987`/`v2`/`pingu46/987` (side), and `pat7` (side/top & front). Only identity and X-mirror fly under D4 around `+z`.
- **Chain-starts-engine (`chain_starts_engine/`)**:
  - Closed `chain_tracted` machines (`PL18-24`, 900 gt) start resting engines with 0 engine kicks and 0 adapters: single start (`259b`/`319b`), sweep-by up to `dz=+40`, 3× sequential cascade along `N=19`, 5-high vertical engine-to-engine tower (`511b`), cross-family cascade (`e48` → 45b `fm987`), plus 1-block direct riding adapters for `fm987`/`v2`/`pat7`.
  - Open chains: `yours` launches `e48` (or a 3-high tower of them) into free flight at `PL15-20`; `engine_pulls_24_c` starts `e48` from chain layer 5 at `PL16-25`.
  - Passive launching of a closed `N=3` machine (`a2`, 144b) fails: all 4 minimal updates must occur on the exact same tick (`dt = 0`).
- **Adapting all 10 `PL12#` chains to PL15/16 (`adapted_chains/`)**:
  - 1-block gate-widening (`13 b/l`) widened 6 of 10 chains: `new_13_straight` (`PL14-40`, flat 2+2), `new_11_diagonal_down` (`PL14-38`), `chain_2` (`PL14-27`), `chain_1` (`PL14-23`), `new_3_diagonal_down` (`PL13-26`), and `chain_4` (`PL14-18`, flat 3+1). Remaining 4 (`chain_0, 7, 9`, `new_15_diagonal_up`) adapted to `PL15#` (`15 b/l`) and `PL16#` (`16 b/l`) via ballast.
  - 15 zero-adapter engine starts verified on adapted 2+2 chains (`PL15-40`, `PL15-38`, `PL16-38`, `PL15#`, `PL16#`).
- **Closed `engine + chain + engine` records below `PL18` (`hook_pl16/`, `hook_pl16_allN/`, `hook_pl17/`, `hook_2plus2/`, `hook_pl15/`)**:
  - **`PL16-28`** (900 gt): `e48` front + 3+1 chain (`f178`) + `v2`/`fm987` rear (only 1 added slime block on rear) across `N = 4` (`154b`), `9` (`224b`), `14` (`294b`), `19` (`364b`); other `N mod 5` not found. The `N = 19` machine also starts a resting PL15 engine from its middle chain at `PL16-28`.
  - **`PL17-28`** (`271b` at `N=12`, `411b` at `N=22`, starts resting PL15 engine at `PL17-26`) and zero-transient **`PL17#`** (`239b` at `N=10`, `384b` at `N=20`).
  - **2+2 hooks & loops**: `PL16-26+` rear hooks on flat and diag-down 2+2 chains; first closed 2+2 loops at `PL22-38` (flat) and `PL22-27` (diag-down). `3+1 -> 2+2` hybrid transition reached 1 block shy of cycle 0 at `PL16` and full cycle 0 at `PL17`.
  - **PL15**: **`PL15-28`** front hook works (`e48m` pulling 24L 3+1 chain); no closed `PL15` machine or non-engine tail cap found across all 27,618 3+1 shapes or split-segment 2+2 (`90/91` cycle 0 at `PL15`, weight-feasible).
