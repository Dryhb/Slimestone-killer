# Handover: joining chains and engines (2026-12-30, halted for usage)

Simulator only, nothing tested in the game. `restart/` holds the code and the machines.
PL notation: PL12 = 12 or more, PL12# = exactly 12, PL13-30 = range, PL9.12.15 = list. A gap in a list means "not run", unless it says "breaks".

## Goal
Hook a backward chain (4 moves in 15 gt, 5.333 b/s) to an engine at push limit 15 or 16, so that **engine and whole chain** fly on for ever.
Weaker goal: the engine pulls the chain's front correctly and stays unharmed.

## Results
| What | Limits run | State |
|---|---|---|
| Engine pulls the front of a chain: `weak/w0` `w1` (engine 4in15_pat7), `w2` (fm987_4in15) | PL16-18.20.22; 15 and 30 break | **works**. Engine unharmed; the chain stalls from its loose tail, 12 gt per layer |
| Engine + 3 layers + engine, 144 blocks: `closed/a2`, `a3` | PL20-21.24; 19 and 30 break | **works**, every block 4 in 15 for 900 gt |
| a3 made lighter with `diet`, 136 blocks: `closed/diet_a` | search flew it at 20, for 90 gt only | not checked in a long flight |
| Engine + 5 layers + engine, 167 blocks: `closed/a0` (`a1` is a sister, no long flight) | PL20-21.24; 19 and 30 break | **works**, 900 gt |
| Engine + 9 layers + engine, 211 or 212 blocks: `closed/b0` `b1` `b2` | PL18-20.22.24; 17 and 30 break | **works**, 900 gt |
| Lighter version of b1, 207 blocks: `closed/diet_b` | PL18-19; 17 breaks | works, 900 gt |
| Engine + chain + engine at push limit 15, 16 or 17 | - | **not found** |
| PL 15 engine (48 blocks) pulling a chain | searched at push limit 15 | not found, best 24 gt |
| Small cap for the tail (last layer pulled 4 times) | searched at 16 and 26 | not found, best 12 and 21 gt |
| Fork with arm B turned upward: `join/A/fork/out/fork_turn18_85` | PL17-20; 16 breaks | works, 85 layers (see the earlier report) |

## What we learned
- **Front end**: layer 1 only misses its pull. One sticky piston, carried and powered by an engine segment, gives it. Layer 1 also needs 2 or 3 extra blocks riding on it:
  in a chain the front seam's pistons ride there, and they tell its own push pistons to come back in.
- **Tail end**: the last layer misses 3 pushes. Its push pistons do fire once, but something behind has to (1) carry them by glue contact, (2) move away from their side
  in the tick in which they fire, else they come back in 3 gt late, (3) do so after them: the order of strokes in a tick counts.
- A second engine behind does all that. It takes +1, +2, +3 pistons in three slots, plus 2 to 4 contact blocks.
- **Why 17 fails so far**: in b1 one stroke is left at 18: the rear segment with 4 own glue, 3 contact blocks, 8 own pistons, 3 chain pistons.
- Riders by count: a tail pulled 4 times makes the layer before it carry 7 pistons (15 blocks with a body of 8). So a cap at 15 or 16 is possible by weight; it is the geometry that is missing.
- Cut tests on b1 at push limit 18: without the front engine the chain stops within 30 gt; without the rear engine the chain stalls from the tail and the front engine flies on.

## Can a2 (3 layers) be made longer?
**Probably yes, in steps of 5 layers, but that exact lengthening was not run.**
- Evidence: the same front hook (w2) drives 3, 8, 16 and 24 layers, and closed machines exist with 3, 5 and 9 layers. a0 and b1 have other rear engines or rear places than a2.
- Why copying layer 3 breaks: the layers are **not evenly spaced at tick 0**. From layer to layer the step is (1,1,-2), but once in every five it is (1,1,-1).
  Five layers together are (5,5,-9). The kicked pistons also repeat every 5 layers.
- Recipe: do not copy. Take layers and kicks from `weak/w2` (24 good layers, labels 2 to 25), keep labels 2 to 9 instead of 2 to 4, and move the rear engine, its added blocks
  and the blocks added on the last layer by (5,5,-9). The rear engine then keeps its phase, so its own kicks stay the same (moved too).
- Trap: honey and slime alternate from layer to layer, so 5 more layers swap them at the tail. If +5 breaks, swap the glue of the chain layers or use +10 = (10,10,-18), which keeps it.
- Or let the search do it: `rear` with `MORE=1` also tries 5 more layers (that is how b1 was found).

## Checked, and what is only a claim
- Checked by me, 900 gt, every block: a0, a2, a3, b0, b1, b2, diet_b. By two programs of mine (Rust search, Python judge) on the same engine code with a bigger box.
- Not checked: a run in the repo's own `fly`, and the game.
- They start from the `.kicks` (queued piston strokes), **not from a block update**. No normal start was looked for.
- The last "wider" search at 17 was **not wider**: a setting (6 tries) kept all bodies at the usual size, so it repeated the earlier one. Bigger bodies at 17 are still untried.
- "Not found" always means within these searches, not impossible.

## How to run (6 cores or fewer; now the limit is 5)
1. Put `restart/join` and `restart/chains` in a scratch folder X. Set `DIR` in `X/join/A/sjs/src/lib.rs` to `X/` (with the slash), and the old scratch path at the top of the `.py` files.
2. Build: `. env.sh` of the repo, then `cargo build --offline --release -j5` in `X/join/A/sjs` and in `X/join/C/huge`.
3. From `X/join/A` (settings are environment variables: LIMIT, ADD, PER, EVO, OUT, KEEP):
   - front hooks: `LIMIT=16 PER=6 EVO=90 OUT=hook/e16 sjs/target/release/hook 15 6 12 35 fm987,pat7,e48`
   - rear engine: `LIMIT=18 ADD=4 MORE=1 EVO=60 OUT=hook/j18 sjs/target/release/rear 45 5 weak/w0,weak/w1,weak/w2 fm987,v2,fm987m,v2m`
   - rear engine on every chain shape: `... rear SECS THREADS TRIES ENGINES pure`. For bigger bodies set EXTRA=2 **and TRIES of 24 or more**.
   - cap: `cap SECS THREADS weak/w2` or `cap SECS THREADS TRIES pure`; weight: `diet SECS THREADS OUTDIR FILE,FILE`
4. Judge, from `X/join/A/hook`: `python3 whole.py 17,18,19 closed/b1` (all blocks), `python3 long.py x w0,w1,w2` (front hooks).
- The restart copy itself was not built or run.

## Next steps
1. Lengthen a2 or b1 by the recipe above (quick).
2. Rear hook at 17, then 16: bigger bodies, chain shapes that need fewer contact blocks, and a last layer with 2 pulls and 2 pushes (then the rear engine carries 2 pistons, not 3).
3. Cap: spread the pulls over the last 3 or 4 layers (1, 2, 3, 4 pulls): at most 5 riders per body by count.
4. A start by ordinary block updates (`target/release/import`).
