# Looking for a 15gt wiring

**There is no 15gt engine yet** (2027-01-02). Everything below is from the 1.5 C engine; `engine/` is untouched.
All scores are for one motion program: the 18gt engine's strokes at a 15gt period, on its layout.

## What is known

1. **The motions work at 15gt.** With every natural piston event dropped and the strokes run from a timetable (`drive.c`, power
   faked where needed), 50 periods ran with wait G removed: 0 of 7592 strokes failed and the final layout equals the 18gt one.
   Removing G and B also runs; B alone gave 120 failures (not followed up). So pushes and block positions allow 15gt. Redstone and
   updates are what is missing.
2. **The engine's own order matters.** Strokes of one tick run in the order their updates arrived. A first search let itself pick
   that order and reported 48; on the real order the same candidate scores 164. Use only the real order (`hsearch.c`).
3. **Colouring alone cannot fix it.** For a given timetable, `minpow.py` finds the fewest strokes that lack the right power over
   all colourings of the blocks in reach: 2 per period for the best timetables, 3 for the plain 15gt one, 0 for the real 18gt.
   It covers existing blocks only, not added ones, and power only.

## Best so far

`results/v1_0.txt`: score **86** over 3 periods (power 6, trigger 9, extra 25). The real 18gt scores 0.
Score = 3 x power + 2 x trigger + 2 x extra + 6 x cells that do not repeat + 20 x strokes that cannot run.

| fails each period (model z = `start.txt` z as moved along) | what is missing |
|---|---|
| sticky (1,12,4) push, beat 2 | power and trigger. This is the stroke of the removed wait G |
| sticky (1,11,2) retract, beat 3 | power (it is powered when it should let go) |
| (1,13,2) push, beat 3 | trigger |
| (2,10,8) retract, beat 4 | trigger |

The last search (`vsearch.c`, recomputes the colouring after each timing change) was stopped after about 15 minutes on 8 cores.
It lowered the score from 100 by removing unwanted events, not these failures.

A score of 0 would still need a free run with nothing dropped or forced for 50 or more periods before it counts.

## Next

- Change the motion where it fails, not only timing and colour. Untried: extra pistons that carry redstone or give an update;
  pushing and retracting a sticky piston in one tick to place redstone at once; using the order inside a tick to switch power.
  More in [IDEAS_agent.md](IDEAS_agent.md).
- Relay pistons can supply a missing trigger, not missing power.
- Also untried: a timetable search with wait B dropped, and other motion programs.

## Run it

Needs gcc, gdb and python3. At most 8 cores. From this folder:

```bash
sh tools/analyze/analyze.sh
```
```bash
cd tools/search && python3 -I export.py ../out && sh build.sh hsearch && D=../../source_understood/V1_5_18gtEngineStartTimings && ../out/hsearch $D/start.txt $D/push.txt ../out/model.txt 1 1 0 ../out/base.txt
```
```bash
cd tools/search && sh vrun8.sh 3600 run1 results/v1_0.txt results/h1_1.txt ../out/base.txt ../out/base.txt ../out/base.txt results/best48.txt results/v1_0.txt results/h1_1.txt
```
```bash
cd tools/search && python3 -I minpow.py 1 results/v1_0.txt && sh report.sh 1 results/v1_0.txt
```

```bash
cd tools && gcc -O2 -ffp-contract=off -Wno-unused-function -DBX=96 -DBY=96 -DBZ=192 -o out/drive search/drive.c -lm && python3 -I search/timetable.py out G 50
```

| file in `tools/search/` | what |
|---|---|
| `export.py` | 18gt trace to `model.txt`: strokes, waits, carried blocks |
| `drive.c`, `timetable.py` | result 1; needs a large box (command below) |
| `hsearch.c` | the scorer on the real order, and a search over colours, blocks and timing |
| `gen_vsearch.py`, `vrun8.sh` | makes and runs `vsearch.c` |
| `feas.sh`, `minpow.py`, `report.sh` | exact power check; failing strokes of a candidate |
| `results/` | `v1_0` best, `h1_1` before it, `best48` from the first (faulty) score |
