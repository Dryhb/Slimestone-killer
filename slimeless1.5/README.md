# slimeless1.5

Piston machines for Minecraft 1.5 (no slime). Separate from the 26.3 work in the rest of the repository.
How they work: [HOW_IT_WORKS.md](HOW_IT_WORKS.md).

| folder | what |
|---|---|
| `source/` | the raw images, schematics and world. Do not edit |
| `source_understood/NAME/` | `start.txt` (blocks at rest), `view.txt` (top or side), `push*.txt` (triggers) |
| `labelled/` | the images with rows and column numbers |
| `engine/` | copy of `Lean-MineCraft-Model/ai/engines/MC1.5/Core_tnt`. **Never change it without asking** (`SOURCE.sha256`) |
| `tools/` | `run.c` (harness, adds `at N` triggers), `show.py` (draws a run), `convert.py` (rebuilds `start.txt` from `source/`) |

```bash
sh slimeless1.5/tools/build.sh
```
```bash
cd slimeless1.5/source_understood && ../tools/show.py bridge_2way bridge_2way/push_left.txt
```

File formats: `engine/README.md`.

## Results (2027-01-02)

All from the 1.5 engine (the harness gave the same blocks as the plain engine on two cases). The C engine is trusted to match the game.

The 18gt engine, now the only focus: [ENGINE_18GT.md](ENGINE_18GT.md) (layout, wiring, speed limit), with every stroke
in [ENGINE_18GT_strokes.txt](ENGINE_18GT_strokes.txt). Scripts: `tools/analyze/analyze.sh`. The harness also takes a
`set x y z block` trigger, which writes a cell with no updates.

A 15gt wiring for it is being searched and **has not been found**: [SEARCH_15GT.md](SEARCH_15GT.md).

| design | trigger | what happens |
|---|---|---|
| `bridge_2way` | B1, then A1 (`push_left`). The drawn state is the left position: `push_right` is left, release, B12, A12, release | middle moves 1 block that way; the round trip gives back the start exactly. B and A on one tick leaves A stuck. Columns 2-10 repeat: 1 to 4 units tried |
| `downwards_extension_small` | power A1 | cascades, every row moves 1 right. Needs glass at A3, which the image lacks |
| `downwards_extension_big` | `push`: push A row, update C1, push B row | cascades, every row moves 1 right. **The three starting actions are inferred**, the image does not show them |
| `backwards_wire` | `push_right`: power the right end of row A | signal runs leftward to B1 in 12 gt. Pushing B1 (left) stops after the first group |
| `delay_circuit` | `push_A`, later `reset_B` | A reaches the far end at tick 33; after B the rows are ready shape again, 1 block further right |
| `V1_5_24gtEngine` | redstone block for the diamond block | flies 1 block per 24 gt |
| `V1_5_18gtEngineStartTimings` | redstone block under the sign (inferred) | flies 1 block per 18 gt; the 16 blocks that stay behind are only the starting trigger; the rest repeats exactly |
| `Simple_Manual_Engine` | lever off | moves one step and stops; the user re-activates it (a second step is not reproduced yet) |
| `Incremental_1_5_Engine`, `Instant_Sidewards_Extension_V3`, `V1_5InstantExtension`, `downwards_extension` | unknown | not run (trigger search stopped) |

Gold, iron and diamond blocks are written as `sandstone`, signs are left out.
