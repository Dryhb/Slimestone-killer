# Speed hunt: fmdb open problem 13

Engines for the speeds that fmdb did not have yet. Stopped for the day on 2027-01-01.
All results are from our engine at push limit 12 unless said otherwise. **Nothing is tested in the game.**

## Where it stands
| blocks per cycle | targets | built | note |
|---|---|---|---|
| 1 (`1 in T`) | 147 | **147** | all contain slime and honey, up to about 175 blocks |
| 2 (`2 in T`) | 190 | **41** | stopped during the first round, most of the rest never had a long try |
| 3 (`3 in T`) | 389 | **0** | `3 in 20` and `3 in 22` fly at PL13 (`ideas6/`), stop at PL12 |
| 4 | 392 | - | not searched |
| 6 | - | - | none; see [IDEAS-6.md](IDEAS-6.md) |

The targets come from `../scratch/missing_speeds.md` (`targets.txt`, `targets2.txt`, `targets3.txt`). Pictures: `speed_sequence.png` (1 block), `speed_sequence_2.png` (2 blocks).

## Construction
A ring of segments. Each moves the next one 3 gt later (pushed into a redstone block), 4 gt later (observer) or 6 gt later (sticky pull), as on the problem page.
For B blocks per cycle the trigger goes B times round the ring, and the delays add up to T. The builder of `tools/` places slime, honey, pistons and power; the engine in `engine/` decides.

## What we learned
- Two blocks with an odd T need two rounds that differ. The planner takes long rings only when they differ in one segment (`src/ring.rs`, `laps`).
- Three blocks: the planner took 6 short rings with 2 segments (T 19 to 22) and none with 3 or 4 segments. In the rejected ones some move has no piston the builder knows.
- Pauses put into FM-986 (`3 in 13`): 23 timings planned, none built.

## Files
| what | where |
|---|---|
| machine and layout per speed | `found/BinT.txt`, `found/BinT.layout` |
| search tables | `progress.tsv` (1 block; has T = 60 too, which fmdb has), `progress2.tsv`, `progress3.tsv` |
| improved 1-block engines | `best/` (47, the pass was stopped; `best.tsv` is old, it is only written at the end) |
| 3-block builds at PL13 | `ideas6/` |
| logs | `*.log` |

Tools in `src/bin/`: `hunt` (search), `polish` (make 1-block engines smaller), `page` (local web page), `scan`, `scan6` (which rings the planner takes),
`build6` (build words at any push limit), `stretch`, `stretch6` (pauses in an engine's timing), `even` (evenly spread words; stopped early, proves nothing).

## Run (from the root, at most 8 cores)
```bash
source ./env.sh; taskset -c 0-7 cargo build -j8 --release --manifest-path speeds/Cargo.toml --target-dir target
```
```bash
taskset -c 0-7 target/release/hunt --moves 2 --jobs 8 --seconds 60 --rounds 4
```
`--moves` is the blocks per cycle (1 without it). Speeds that have an engine are skipped.
```bash
taskset -c 0-7 target/release/polish --jobs 8 --seconds 120
```
```bash
taskset -c 0-7 python3 speeds/check.py speeds/found 2
```
`python3 speeds/plot.py 2` draws the picture for 2 blocks.

## Look at them
```bash
taskset -c 0-7 target/release/page
```
writes `speeds/web/` (a local page with these engines and the three older 3-block ones; `web/` is not touched), served by the `speeds` entry of `.claude/launch.json` (port 8127).

## Open
- Chapter 2: run `hunt --moves 2` through all its rounds.
- The engines are large: blocks grow with T. A bouncer (`T = 2dQ + R`) would make the slow ones much smaller; not tried.
