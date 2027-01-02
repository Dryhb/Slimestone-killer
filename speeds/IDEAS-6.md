# 6 blocks per period: where we are and ideas (2027-01-01)

Simulator only, **nothing tested in the game**. No more searches for now: every test below waits for an OK, and should stay small.

## What exists
- **No new "6 in T" speed** (T sharing no divisor with 6) found in `catalog/`, the fmdb database, `search/` or `speeds/found`.
  `diagonal/` was only read: its engines take 30 gt per step.
- Engines with 6 blocks per period do exist: `search/suite/fm987_6in21_pl24.layout` and `search/pingu/5.71bps-6-moves-66-blocks-PL24.txt`.
  But 6 in 21 is just the speed 2 in 7 (5.71 b/s). Flown: PL24 yes, PL23 no.
- The same family flies **7 in 24** (PL28), 8 in 27 (PL32), 10 in 33 (PL40). Many blocks per period works, at a high push limit.

## Side find: 3 blocks is close
| speed | push limit | file |
|---|---|---|
| 3 in 20 | PL13 (12 stops) | `speeds/ideas6/3in20_pl13.txt` |
| 3 in 22 | PL13 (12 stops) | `speeds/ideas6/3in22_pl13.txt` |

`hunt` drops such builds because it only keeps PL12.

## Why the ring method struggles
Seen:
- All 41 "2 in T" engines are two equal rounds with one delay different (3/4: 23, 3/6: 18). The search mostly only tries such words.
- Rejected 3-round words (333333334, 636636333, 336336334): **for some single move there is no piston at all** that the builder knows.
  So letting a segment use other pistons in other rounds is not the fix (the planner already combines pistons).
- The planner accepts some longer words, all with 2 segments: 4 in 25, 5 in 31, 6 in 37 (`333333333334`). Nothing with 4, 5 or 6
  built in about 4 minutes; cause not known. No 3-round word with 3 or 4 segments was accepted.
- Coverage is thin: 23 of 14,742 words for 6 blocks, 170 of 4,738 for 5.
- `stretch` (pauses in FM-986, 3 in 13): 23 timings planned, none built.

Guess: at the start of each round all segments stand the same way, so only the pistons' places can tell which round it is.
With one odd delay, the rounds next to it can be told apart, the middle ones cannot. That would fit: 2 rounds work, 3 rarely.

## Ideas for push limit 12, best first
**dryhb, 2027-01-01: ideas 1 (counter) and 2 are out.** A counter only repeats a slower speed: `6 in T` must share no divisor with 6. Joining a 2- and a
3-state part is the same kind of thing, and diagonal 3+3 (6) is really 3 blocks per axis. Left: more movers per segment (3), the 6 in 37 ring that the planner
takes (5), the longer waits in 6 in 21 (proof only); long slow rings (4) only help after one of these works.

**1. A counter segment (cam).** One segment that does not move once per round, e.g. 2, 1, 0 moves over three rounds. Its redstone or
glue lines up with a piston in only one round, so every round gets its own state.
First test: a few hand-written words, planner only, 3 blocks before 6.

**2. Join a 2-state part and a 3-state part in one ring.** The delays add up, and 2 × 3 = 6 states. The 2-state part already exists
(the 41 engines). First test: find one 3-state part that works in a long ring. If there is none, drop the idea.

**3. More movers per segment.** The ring gives each segment one mover. The 6 in 21 engine has 4 segments moved by pushes and pulls
from different segments. Change how many moves each arrow makes (5+1, 4+2, 3+3) and put in delays of 4.
First test: planner only, a handful of variants. Its push limit is 24 now, so this needs more segments to get lighter.

**4. Long slow rings.** With T of 100 or more, pistons have time to be brought back, so segments could stay light. But more segments
alone probably will not get past the planner, so only together with 1, 2 or 3.

**5. Help the builder.** Count why it gives up on 4 in 25, or let it start from a working 3 in 20 layout (`ring::build` takes one).
If 4 in 25 never builds, 6 will not either.

**6. Diagonal.** fmdb counts x + z, so 3 east and 3 south in 25 gt is a "6 in 25" with only 3 moves per direction. Pure guess that it
can be built. First step: see how FM-1359 (1 + 2 in 29) does it.

## Proof only (high push limit, not PL12)
Change the waits of the 6 in 21 engine: its segments move 6 times, 3 gt apart, then wait 3 gt. A wait of 5 or 7 gives **6 in 23** or
**6 in 25**, at about PL24 if it builds at all. Test: `target/release/stretch6 TIMING` (timing from `graph-construct timing`). Never run.

## Dead ends
Joining a 2-block and a 3-block engine, or a slow "gearbox" that tows a fast one: joined parts have the same speed, and then T shares a
divisor with 6.

## Tools added (`speeds/src/bin/`)
`scan6.rs` (which words the planner takes), `build6.rs` (build words at any push limit), `even.rs` (evenly spread words; stopped early,
proves nothing), `stretch6.rs` (pauses for 6 blocks).
