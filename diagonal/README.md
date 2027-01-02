# Engines in any direction

Flying machines that move along an axis, diagonally (1,1,0) or along the spatial diagonal (1,1,1).
The builder in `../tools` only knows straight flight; here blocks are the design and the engine judges (`../jsim`, simulator only, nothing tested in the game).

**Goal:** an engine that flies both (1,1,1) and (-1,-1,-1) at push limit 12 with slime as the only sticky block.

```bash
source env.sh; taskset -c 0-7 cargo build -j8 --release --manifest-path diagonal/Cargo.toml --target-dir target
```

| tool | what it does |
|---|---|
| `target/release/diagonal check [--all] [--pairs N] FILE..` | what starts it, which way it flies, at which push limits (8-30). `--all`: in all 48 orientations |
| `target/release/diagonal strokes FILE..` | which blocks each piston moves |
| `python3 -I diagonal/py/halves.py FILE..` | the two halves of an engine |
| `target/release/near BASE.. --limit 12` | all engines one or two edits away from BASE, tried for flying both ways |
| `target/release/search SEED..` | random local search (stalls early: prefer `near`) |
| `python3 -I diagonal/py/convert.py IN OUT` | `.litematic`/`.schematic` to `.txt`, `.txt` to `.litematic` |

## The three engines it starts from (`engines/`)

By KK with GPT 6.2 Sol (FM-2036, FM-2041) and `bidirectional-13`. All take 30 gt per step on each axis.

| file | blocks | flies | push limit | sticky blocks |
|---|---|---|---|---|
| `fm2036_uni.txt` | 24 | one way, (-1,1,1) | PL12 only | slime |
| `fm2041_honey.txt` | 24 | both ways | PL12-30 | slime and honey |
| `bi13_slime.txt` | 25 | both ways | PL13-30 | slime |

- Each has two halves of 3 pistons, 3 observers and the rest slime or honey (12 + 12; `bi13` 13 + 12).
- **Search for starts at push limit 12, not high up:** FM-2036 needs a push of 13 blocks to be refused and does not fly with more.
- **Orientation matters:** the game updates neighbours in a fixed order by direction. FM-2036 turned or mirrored flies along one axis, two axes or not at all.
- A stroke count alone lies (loose pieces still get strokes): the search wants each stroke to repeat the one a period before, and `fate` has the last word.

## Speed (i5-13420H)

About 1 million ticks/s on a thread, 5 million on ten. Setting a machine up is 2% of a run, the ticks are 89%.

## Searches of 2027-01-01 (engine only, nothing tested in the game)

| search | command | result |
|---|---|---|
| 1 and 2 changes around the seeds, PL12 | `near` (`results/near12.log`) | nothing. 7 of the 8 bi13 starts were orientations where bi13 itself is not two-way: still to do with `near --upright` |
| every slime of bi13 as slime, sandstone or glass | `solid` (`results/solid.log`) | 1,594,323 mixes, 4 mirrorings: only the all-slime original flies both ways at PL13, none at PL12, also not with one block gone |
| halves of any speed, new blocks, up to 36 blocks | `explore split`, 2 min | 516,833 candidates: no two-way diagonal, no odd direction |
| halves that are threefold about (1,1,1) | `explore thirds`, 5 min | 118 million candidates: none |
| layout solver: places first, engine after | `solve` (`results/solve.log`, `found/solve/layouts.txt`) | accepts FM-2041 and bi13 as controls |

`explore` and `solve` keep two-way diagonals and odd directions (2,1,0), (2,1,1) and so on; one-way straight or diagonal flights are not kept.
