# 2-Way 6gt / 7gt Flying Machine Engine (PL12)

A horizontal bidirectional flying machine engine for Minecraft Java 26.3 (verified in the `jsim` simulator; not tested in-game) that flies at **6 gt/block (3.333 b/s)** in one direction and **7 gt/block (2.857 b/s)** in the opposite direction, from the exact same resting blocks.

## Specs

- **Speed:**
  - **East (`+x`):** 1 block every **6 gt** (3.333 b/s)
  - **West (`-x`):** 1 block every **7 gt** (2.857 b/s)
- **Push limit:** **PL12** (West module = 10 blocks, Middle = 11 blocks, East = 12 blocks; fails at PL11, works at PL12+)
- **Size:** **7 × 4 × 3** (`x=0..6, y=0..3, z=0..2`), **33 blocks** total
- **Directionality:** **Non-directional (8/8 horizontal rotations and mirrors)**
- **Resting state:** Zero extended pistons at rest; all 33 blocks stay intact over 1000+ gt in both directions
- **Triggers from rest (at PL12):**
  - **7gt West (`-x`):** `extend 3 1 1` (or 1–2 gt power pulse to sticky piston `[3, 1, 1]`, e.g. 1gt redstone pulse at `[2, 1, 1]`, `[3, 1, 2]`, or `[3, 2, 1]`)
  - **6gt East (`+x`):** `extend 3 0 1` (or 1–2 gt power pulse to sticky piston `[3, 0, 1]`, e.g. 1gt redstone pulse at `[3, -1, 1]`, `[3, 0, 2]`, or `[4, 0, 1]`)

## Files

- `engine_6gt_7gt.litematic` / `engine_6gt_7gt_west.txt` / `engine_6gt_7gt_east.txt` — primary design (silent `iron_trapdoor` relay)
- `engine_6gt_7gt_noteblock.litematic` / `engine_6gt_7gt_noteblock_west.txt` / `engine_6gt_7gt_noteblock_east.txt` — `note_block` relay variant (also 33 blocks, PL12, 8/8 orientations; `oak_fence_gate` also works identically)

## How it works

Built by modifying Xyor's `FM-1756` 2-way 6gt architecture:
1. **Breaking the 3-module symmetry:** In a redstone-block 2-way 6gt engine, the collapsed state of Middle + East is identical in both directions, so delaying one side by 1 gt normally lets the opposite side fire early. Replacing East's 6gt redstone block (`[4, 1, 2]`) with a sandstone + upward observer (`[4, 2, 2]`) watching Middle's glass block (`[3, 3, 2]`) keeps **6gt East** running at 3+3 gt while staying off at tick 5 during **7gt West** (because the observer itself moved on tick 2 and only pulses at tick 6).
2. **4gt + 3gt West cycle:** Middle carries an upward observer (`[4, 2, 0]`) watching an `iron_trapdoor` (`[4, 3, 0]`), flipped by East's redstone block (`[6, 3, 0]`) when East lands at tick 4 (`t=2 -> land t=4 -> observer fires t=6 -> 4 gt`).
3. **Zero-sandstone direct `OU -> Under` 0-ticking:** `[4, 2, 0]` outputs directly down into East's updater piston (`[5, 1, 0]`, lands at `[4, 1, 0]`) first and quasi-powers/updates East's pusher (`[5, 0, 0]`, lands at `[4, 0, 0]`) second, 0-ticking both at tick 6 so Middle moves on tick 6 and fires again on tick 9 (`6 + 3 = 9`, total cycle `9 - 2 = 7 gt`). Because this ordering is purely vertical, all 8 horizontal orientations work.
4. **Resetting without spurious pulses:** In `[4, 0, 0]`'s `-x` push list, `[4, 3, 0]` (trapdoor) has a larger BFS index than `[4, 2, 0]` (observer), so the trapdoor lands and turns off *before* the observer lands at tick 8, keeping the observer quiet until East returns at tick 11.

## Verify

```bash
target/release/fly --limit 11 two_way_6_7/engine_6gt_7gt_west.txt
target/release/fly --limit 12 two_way_6_7/engine_6gt_7gt_west.txt
target/release/fly --limit 11 two_way_6_7/engine_6gt_7gt_east.txt
target/release/fly --limit 12 two_way_6_7/engine_6gt_7gt_east.txt
two_way_6_7/target/release/verify two_way_6_7/engine_6gt_7gt_west.txt two_way_6_7/engine_6gt_7gt_east.txt
```
