# All ideas, sorted (project halted 2026-12-28)

Goal: a flyer faster than 5 b/s with a push limit under 16, best 12. **Best real engine above 5 b/s: 5.333 b/s at PL15** (`engine_PL15_48` in `search/imported/`, not ours). Ours: PL16 (`search/suite/fm987_4in15_4in15_pl16.layout`).
Ideas for other speeds (not this goal): [../speeds/IDEAS-6.md](../speeds/IDEAS-6.md).
Start with [README.md](README.md). Measurements: [CHAINS.md](CHAINS.md), [RING.md](RING.md). Where the Discord ideas came from: `DISCORD_IDEAS.md` (kept out of git).

Words: one slot = 3 gt. 5.333 b/s = 4 moves and 1 rest in 5 slots (15 gt). A chain = equal layers in a row with open ends; an engine = both ends closed.

## Rules for any new search
- **A search for 5.333 b/s at push limit 12 starts from at least 6 segments** (Pingu: "99% sure can't be 4 segments"; a judgement, not a proof). 3 to 5 segments only make sense for push limit 13 to 16.
- At 15 gt a segment rests 1 slot in 5 and its pistons only fire while it rests. So **one segment moves another at most once per cycle, and every segment needs 4 different movers**, each
  resting in another slot.
- Permanently lit observers are left out (dryhb). At most 6 CPU cores (dryhb).

## A. Close Pingu's PL12-37 backward chain - most promising
`backward4` runs at 5.333 b/s with no stroke over 12. Only its ends are open. Three ways:

**A1. Two backward chains side by side that pull each other's back ends** (from the two bedrock graphs of dryhb). Needs no forward chain.
- The idea in words (dryhb/Pingu): "u need at minimum 4 pistons to push a segment, if they had only one additional pull across 4 different segments with offset timing it could pull the start pulse".
- `bedrock_ladder_pl15.png`, complete, 12 segments with 13 to 15 on them: chains C-B-F-H-I-L and A-D-E-G-J-K. Inside a chain each segment is pushed 3 times by the one before and pulled once
  by the one after. **The back ends C and A get 4 pulls from 4 different segments** (C: B, F, D, G. A: D, E, B, H). **The front ends L and K are pushed 4 times by the one behind.**
  It can be made longer at the fronts; the hard part is the 8 segments in the middle. `bedrock_two_chains_pl15.png` is the same idea with the fronts cut off.
- Not to be copied as it is: bedrock has 6 slots with 2 rests there, and 3 or 4 pushes from one segment. Java at 15 gt cannot do that (see the rules above).
- What is missing at the ends of `backward4`, counted with 12 layers: at the back the last three layers lack 3, 2 and 1 moves (six in all, in three slots); at the front layer 0 lacks one push.
- Steps: (1) take away the pistons at the ends that serve nobody; (2) for every missing move list all places for a piston, who carries it and what powers it; first with a limit near 30 to see
  if there is room, then 15; (3) start at the back with the slot in which three layers lack a move; (4) if one chain cannot do it, put a mirrored second chain beside it and try all 5 time offsets.
- Blind annealing on the ends (`closeit`, 45 s each): front 76 -> 15 errors, back 80 -> 45. Most of that is probably step 1 only. `closeit` does not have the update rules of `chainfind` yet, and it
  also judges the open far end in the engine: fix both first.
- **2026-12-31 Neon red-team audit (NO-GO at PL12 for 2 parallel backward chains):** verified directly on `tr` traces of all `2+2` and `3+1` chains:
  - `2+2` end bodies (`b = 8`) carry `[4,3,1,0]` (front) / `[0,1,3,4]` (rear) seam riders across slots `1..4`, so slot-by-slot conservation forces **`PL >= 14`** (`d = 2, 3`) or **`PL >= 15`** (`d = 1, 4`); shrinking `b <= 7` breaks the `PL12#` gate push (`13 -> 12`) and `b = 6` cannot span the 5-block height. Widening to `13 b/l` (`b = 9`) pushes the coupler floor to `PL >= 15`.
  - 0-tick `Q2` pullers require their carrier to move away in the same tick, but for every `d in {1,2,3,4}` one of the 4 front pulls always lands on the partner's rest slot.
  - A mod-5 balance proof kills adding any number of `b = 8` helper layers at the ends; `3+1` (`yours`/`chain_4`) or `3+1 + 2+2` still has a 2–10 ride rear deficit; a horizontal `+X -> -X` turn at the same `Y` collides/glue-sticks/QC-crosses between `L_{k-1}` and `L_{k+1}` (`dz = 3..4`).
  - Only a true front-to-rear loop (`v_F(0) + v_R(4) = 0`) via a **forward (`+2`) or sideways (`+1`) chain** has zero conservation obstruction.

**A2. One big loop of a backward and a forward chain** (dryhb). It may be far bigger than we first thought: 10, 15, 20 or more layers.
- In a loop of 5 every layer pays for the closing (estimate push limit 14 to 15). In a big loop only the turns pay, so push limit 12 stays possible.
- With backward (-1) and forward (+2) links a loop needs 2 backward for every 3 forward: 4 + 6, 6 + 9, 8 + 12. Sideways (+1) links also fit. Up/down and left/right have to close too.
- Missing: a forward or sideways chain with 4 moves in 15 gt (see B), and the turns.

**A3. A small loop of 5 layers**: keep the piston groups of `backward4`, place five around a middle, search only the glue between them. Estimate push limit 14 to 15. First as a proof with 2 moves:
backward + sideways + forward, 3 layers.

## B. Find a forward or sideways chain with 4 moves
State: **not found, and not ruled out.** (Next layer sits: forward +2 along the flight, sideways +1.)
- Forward, searched at push limit 16, 100 s per run on 6 cores: 4 layers are right in one slot, 3 with side step (0,1) and 1 with (-1,0) (one block down). In the engine the best goes on for 2 slots, also after a
  45 s walk from each group. Files: `search/wave/layers/forward_4moves_*`. Side steps (1,1): 1 error left; (1,0) and (-1,1): 2; wider steps, 25 s only: 2 to 6.
- Sideways, searched at push limit 16, 25 s only: 4 errors with (0,1) and (1,0), 5 with (-1,0). Other side steps not tried with the good version.
- Push limit 13 to 15: not searched. Push limit 12: only with the first version, whose check was wrong, so that says nothing.
- For comparison: backward at push limit 12 gives about 20 good layers in 18 s. So forward is much harder.
- **How good the search is**: from nothing it found running 2-move chains, backward (11 blocks) and forward (10 blocks, Pingu's has 11). It did not find the 2-move sideways one, and Pingu's
  `backward4` only for about 4 slots in 70 s. So "nothing found" with 4 moves is weak evidence.
- Next: longer runs with (0,1) and (-1,0); then the sideways steps; then push limit 15 down to 13. How to run: `CHAINS.md`.
- **2026-12-31 exhaustive connected-body `PL12–14` search (12 cores, `big/jsim` + `tr`, simulator only):** **0** verified 4-in-15 forward (`dz_base=+1`, `Δz_5=+6`; steep `dz_base=+2`) or sideways (`dz_base=0`, `Δz_5=+1`) chains found across the entire connected single-body periodic class up to `g <= 8` (`b <= 10`, both Slime/Honey alternating and all-slime):
  - Controls passed (`chain_0` reproduced at `PL12#` for `90L x 114gt` = `304/304`, and 2-in-9 `forward_2moves_10blocks` reproduced).
  - Bug found in old `chainfind.rs`: its `wrong()` paper gate falsely rejects real `PL12#` chains (`chain_0` scores `wrong=53`).
  - Covered: all 16 forward + 16 opposite-polarity seam modes (`pure_fwd`, `g=3..7` & sideways `g=5..8`), all 32 rigid `L_0`-glued specs (`4+0`, `0+4`, `2+2`, `g<=8`), generalized multi-layer carriers `L_{-4}..L_{+4}` (`gen_fwd`, exhaustive `g=8` Z-bridges with all 16 sticky masks × 48 kick orders), and ~3.9M structural mutations (`repair_fwd`/`repair_side`).
  - Best near-misses: forward `0` RS-covered at `PL12`, `3/48` at `PL13`, **`17/48`** at `PL14`; sideways `0` at `PL12`, `14/48` at `PL13`, **`30/48`** at `PL14` (all stall within 1–6 slots).
  - **Why:** backward layers sit 2 blocks apart so pistons fit between them (`6 glue + 2 RS = 8 -> PL12`), while forward `dz_base=+1` layers sit 1 block apart, forcing a 3-block Z-bridge (`>= 8 glue + 2 RS = 10 -> PL14` with 0 spare blocks for 0-tick unpowering or gate refusal).
  - **Still open for `PL12–14`:** `g=9` + 1 RS (`PL14`), mixed Slime+Honey / disconnected multi-component bodies, and period-2 non-identical layers (`L_even != L_odd`).
- Easiest way out: ask Pingu if one exists.

## C. The 4push train (Pingu), largest stroke 12 (higher limits not run), 4.44 b/s
- At 15 gt the second row refuses to start again: the piston that the row ahead just fired still comes in, right in front of its glue.
- Ideas: no glue in that lane; glue beside it that takes the piston along; a small piston that pushes only air to give the late update (a search found that by itself); even and odd rows that
  start in different lanes (already gave one whole cycle).

## D. Speeds a little over 5
- dryhb: two fast engines that help each other a bit, between 5 and 5.33 b/s. 7 in 27 (5.185) only pays if one piston works for two segments, and our tables cannot do that yet.

## E. Tricks worth using anywhere
- Push through another piston that waits in front. Our builder does not do that yet.
- A sticky that pulls with a 0-tick pulse stands still for one slot only.
- A glazed terracotta plate takes a push and sticks to nothing.
- Layers that lie diagonally: their slime never touches, so no honey is needed.
- Pistons side by side that update each other (dryhb): it is how the PL16 flyers already work. One redstone block for two pistons (dryhb): possible, no gain found yet.
- A guide for the builder that counts how many slots work in a row: `flight_guide.patch`, not applied. Helped at 3 in 12.

## F. Tried enough, or not worth it now
- The 14_pushlimit layers at push limit 13: more than 50 million changes, none runs.
- Two changes on our PL16 machines: 13 million, none at push limit 15.
- Rings of 5 from our own builder: nothing flies. The builder makes far heavier segments than Pingu.
- Slime and honey in one segment in our builder: not lighter in a small test.
- Not tested, outside what our tools know: going up or down, the 3 gt wire chain, falling blocks, boats, the 4.5 gt double sticky.
- From push limit 15 to 14, 2026-12-29: in every slot the strokes together move the moving segments' own blocks and the pistons that do not fire, so push limit 14 needs at most
  14 times the number of strokes in that slot. `engine_PL15_48` has 29 in one: it has to lose a block. Pingu's 46-block PL16 has a single stroke of 16, so it is the best start. About 5 minutes of random search: nothing.
- The push limit 15 trick (move blocks to a lighter segment, let another stroke take a loose one) on four PL16 machines: every change and every pair of nearby changes
  at the heavy strokes, then random triples. `fm987` (and `fm987_v2`) go from two strokes of 16 to one with one block more (`search/pl16_step/`); nothing at push limit 15.
  A second round from there: nothing. Starting at PL16 with one heavy stroke, the last one did not go.
- From `engine_PL15_48` itself (every pair of nearby changes, about 660,000 tries per run): nothing with fewer blocks, nothing at push limit 14.
- It and `fm987` laid over each other differ in 34 places (15 of them hold a piston). No mix within 6 cells of either one is better. This search does not find the
  known PL15 from `fm987`, so "no push limit 15" from it says little.
- 0-tick sticky-piston instant teleportation (`{P_back, P_front}` 2-shot pushers), 2026-12-31 (simulator only, low priority):
  - Verified a zero-updater 1-piston-triggered teleport unit (Variant A, 6 strokes in 1 tick) in `jsim`.
  - Proved `finalTick()` only teleports the single block at `P_back + 2*dir` (not a slime-attached multi-piston group), so each pair still costs 2 pistons for 2 shots (`1.0` shot/piston) and does not cut total piston count below `4N`.
  - Surgical replacement on `fm987` / `e48` (`[4,4,3,0]` rests) cannot reach PL12 (and makes `seg 2` heavier, `16 -> 17`, since `P_back` cannot switch carriers).
  - Only arithmetically helps on scratch `[0,1,2,3]` + 2 pairs (`7.67` own/seg for PL12) or `[0,1,2,3,4]` Ring of 5 + 5 pairs (`8.25` own/seg); scratch SA stalled (`hard=61..88`), so it would require integrating Variant A into `tools/src/construct/`.
- `branch_32` parallel arms (`backward4` slime + honey shifted `(-2,+2,+1)`), 2026-12-31 (simulator only): without the 7 fork-joint blocks the parallel arms run at `PL12` (fail at `PL11`); cutting A only broke B because A's stationary RS jammed B, and deleting either RS from B breaks B even at `PL12`.

