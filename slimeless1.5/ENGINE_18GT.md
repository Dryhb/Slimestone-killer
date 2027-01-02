# The 1.5 18gt engine

`source_understood/V1_5_18gtEngineStartTimings`, started with `push.txt`. All numbers are from the 1.5 C engine (trusted to
match the game), ticks 360 to 377, one period long after the start. Regenerate them with `sh tools/analyze/analyze.sh`
(writes `tools/out/`, about 2 minutes). Positions are `(x, y, z)` with z as in `start.txt`, moved along with the machine.

**Short version**

- 1 block per 18 gt = six waits of 3 gt, one after another.
- One loop sets that. 18 strokes have no slack (listed in `tools/out/loops.txt`). Every other one has at least 3 gt to spare.
- With the same strokes and block motions, removing **one** of two waits would allow 15 gt. This is a bound on paper: no
  15gt wiring has been found (the search: [SEARCH_15GT.md](SEARCH_15GT.md)).

## 1. Layout

A bundle of lanes along +z (the flight direction), 4 wide (x 0..3) and 4 tall (y 10..13). Lane x0 y11 is empty.

- Moving parts: 69 glass, 28 redstone blocks, 32 pistons, 35 sticky pistons. All move 1 block per period.
- The 16 blocks at x=4 that stay behind belong to the starting trigger only.
- Blocks stay in their lane, except for a few that swing sideways or up and come back.

Tick 360. `Ps` piston facing south, `Sn` sticky facing north, `=` extended, `h?` head, `g` glass, `R` redstone block.
First column is z = 0.

```
x0 y13: .   .   .   .   .   Ps  .   Sn  g   g   g   R   g   R   g   Se= g   R
x1 y13: .   Ps  .   Sn  g   Ps  .   R   g   g   R   Sn  g   Ps  g   he
x2 y13: .   .   .   .   .   .   R   Sn  .   Sn  .   Sn  Sn  Sn  .   Sn
x3 y13: .   .   .   .   Ps  .   Sn  g   g   Ps= hs  R
x0 y12: .   .   .   .   Ps  Sn  g   g   g   g   g   g   g   g   g   R
x1 y12: .   .   R   .   Sn  Sn  .   Sn  Sn  .   .   Ps  Sn  g   g   g   Se
x2 y12: .   Ps  .   Sn  Ps  .   R   g   R   g   g   g   R   R   g   R   Pn  g
x3 y12: .   .   .   .   Ps  .   Sn  Ps  .   R   g   g   g   g   Pu  Sn
x1 y11: Ps  hn  Sn= g   R   g   g   Ps  g   Sn  .   .   .   .   Ps= hs  Sn
x2 y11: .   Ps  .   Sn  Sw  g   g   g   g   g   R   .   Ps  hn  Sn= g   R   g   Ss= hs  R
x3 y11: .   .   .   .   Ps  .   Sn  Ps  hn  Sn= g   g   Ps  R   g   g   g   g   g   hn  Pn=
x0 y10: .   .   Ps  hn  Sn= g   R   g   R   g   g   Ps= hs  g   R
x1 y10: .   .   .   .   Ps= hs  Sn  g   Ps  Su  g   R   g   Ps
x2 y10: .   .   .   .   .   .   Ps  Sn  Pw  g   g   R   g   g   R   g   g   g   R
x3 y10: .   .   .   .   .   .   .   Ps  hn  Sn= g   Ps= hs  R
```

## 2. One period

Six beats, 3 gt apart. A beat starts when blocks from 3 gt earlier land; that sets off a burst of strokes **in the same tick**.

| beat (gt) | 1 | 4 | 7 | 10 | 13 | 16 |
|---|---|---|---|---|---|---|
| strokes (pushes and retractions) | 31 | 24 | 34 | 22 | 19 | 16 |

- 73 piston extensions (38 sticky, 35 plain). 17 retract again in the tick they extend.
- 33 extensions push nothing (the arm is there to pull, or to give updates).
- Longest push lines: two of 12 (the limit), two of 11, three of 10. The two 12-block pushes are in lanes (2,12), beat 16, and (2,10), beat 1: no room in either.

## 3. Wiring

Every stroke, with its line, power, what set it off and its room to spare: [ENGINE_18GT_strokes.txt](ENGINE_18GT_strokes.txt).

Three timing tools, all checked in small runs:

| tool | cost |
|---|---|
| a stroke starting updates a neighbour, which fires | 0 gt |
| a block is moved and must land before it powers, is pushed or fires | 3 gt |
| a sticky piston retracts in the tick it pushed: the block **against its head** lands at once (the rest still fly) | 0 gt |

- Of 146 strokes per period, 96 are set off by a stroke starting and 50 by a landing.
- A plain piston that retracts in the same tick only removes its arm; the pushed blocks still fly for 3 gt.
- The third tool is used **once**: sticky (3,12,15) at beat 1 lands piston (3,12,13), which fires upwards in that tick.

## 4. Parts that communicate

105 of the 146 updates come from another lane, 98 of them from the lane right beside or above/below.

Which lanes power which (x,y), as side power or from diagonally above (QC):

| lane | powered from |
|---|---|
| (0,10) | (1,10) (1,11) (2,11) |
| (0,12) | (1,13) (2,11) |
| (0,13) | (0,12) (1,13) |
| (1,10) | (0,10) (1,11) (2,11) |
| (1,11) | (1,12) (1,13) (2,11) (2,12) |
| (1,12) | (0,13) (1,11) (1,13) (2,11) (2,12) |
| (1,13) | (0,13) (1,12) (2,13) |
| (2,10) | (2,11) (2,12) |
| (2,11) | (1,12) (2,10) (2,12) |
| (2,12) | (1,12) (2,11) (2,13) |
| (2,13) | (1,13) (2,12) (3,13) |
| (3,10) | (2,10) (2,11) (3,12) |
| (3,11) | (2,11) (2,12) (3,10) (3,12) |
| (3,12) | (2,12) (2,13) (3,11) |
| (3,13) | (2,13) (3,12) |

Pistons that are not along z (they cross lanes):

| piston | moves |
|---|---|
| sticky (2,11,4) west | a redstone block out and back: **part of the clock** |
| sticky (1,10,10) up | a sticky piston, up and back |
| sticky (1,12,17) east | a glass block |
| sticky (0,13,15) / (0,13,16) east | a sticky piston |
| (2,10,9) west, (3,12,13) up, (3,12,15) up | nothing (updates only) |

`tools/out/lanes.txt` has every link with its count.

## 5. The speed limit

### The loop that drives it

Following "who set this stroke off" backwards from any of the 146 strokes ends in this loop:

| beat | stroke | set off by |
|---|---|---|
| 1 | sticky (3,12,6) push, then (3,11,6) push | redstone lands (+3) |
| 4 | (3,11,6) retracts, (2,11,4) pushes redstone west, (1,12,4) retracts | head lands (+3) |
| 7 | (2,12,4) pushes 10, (2,11,4) pulls the redstone back | sticky lands (+3) |
| 10 | (1,12,4) push, (2,12,3) retracts | redstone lands (+3) |
| 13 | (2,12,2) and (2,11,2) push | piston lands (+3) |
| 16 | (2,12,5) pushes 12 | sticky lands (+3) |

### What is physically forced

Here the update wiring is ignored (assume any update can be built). Kept: a block must have landed before it powers, is
pushed, pulled or fires; power must be gone before a retraction. The slowest loop is still exactly 18 gt:

| from | wait | to |
|---|---|---|
| (2,12,16) pushes north, beat 1 | redstone lands +3 | sticky (2,13,7) push, beat 4 |
| (2,13,7) push | redstone lands +3 | (2,12,4) push, beat 7 |
| (2,12,4) push | power gone +0 | sticky (2,11,4) retracts |
| **(2,11,4) retracts** | **redstone lands +3 (wait G)** | sticky (1,12,4) push, beat 10 |
| (1,12,4) push | power gone +0 | sticky (2,12,3) retracts |
| (2,12,3) retracts | piston lands +3 | (2,12,2) push, beat 13 |
| **(2,12,2) push** | **piston lands +3 (wait B)** | (2,12,5) push, beat 16 |
| (2,12,5) push | piston lands +3 | (2,12,16) push north, beat 1 |

- Removing wait G **or** wait B alone brings the slowest loop down to 15 gt. No other single wait does.
- Then other loops sit at exactly 15. For example, with G gone: lanes (1,11) and (1,12) at z 2..6. So 15 leaves them no slack.
- Below 15 was not analysed.
- Room to spare at 18 gt, per stroke: 0 gt for 18, 3 gt for 59, 6 for 31, 9 for 21, 12 for 17.

### Check

For each of six power links in the two loops, the redstone block was swapped silently for glass just before the beat
(`tools/analyze/cut_check.py`): the stroke did not happen every time. In an earlier run of the same cuts the machine also
stopped flying (front at z 40..41 instead of 53 at tick 600).

## 6. Leads for a 15gt search (ideas, not tested)

- **Wait G.** (1,12,4) waits for the redstone that (2,11,4) pulls back; it needs power at beat 7. Its cell (1,11,4) holds the
  head of (2,11,4) until then, so nothing can be delivered there earlier. Other cells that could power (1,12,4) at beat 7:

  | cell | power | at beat 7 |
  |---|---|---|
  | (0,13,4), (2,13,4) | QC | free |
  | (1,14,4) | QC | free, but above the 4 x 4 cross-section |
  | (0,12,4), (2,12,4) | side | a piston |
  | (1,13,4) | side | glass |
  | (1,12,5) | side | a piston head |
  | (1,13,3), (1,13,5) | QC | a piston |

  A redstone brought to a free cell would also power whatever else touches it; that is not checked.
- **Wait B.** Piston (2,12,5) waits to land after (2,12,2) pushes the line [sticky, piston]. It is the second block, so the
  third tool does not reach it. It would need to sit against the head of a sticky piston that pushes it, or a different piston must
  do its job.
- The update loop in the first table also has six landings. Its beat-4 step (waiting for (3,11,6)'s own head) is wiring,
  not physics, and has to change too.
- Any change moves blocks, so waits elsewhere change. The scripts in `tools/analyze/` are **fixed to this engine** (design,
  starter block, start tick 360, period 18): change those before using them on a candidate. Only a running machine can be
  measured this way.

## Limits of this analysis

The physical loops are a lower bound for **these** strokes and block motions. It does not check that the needed update can
be built, or that power does not arrive too early somewhere else. Stroke costs are 0 or 3 gt as in section 3.

- Order inside a tick is ignored. Of 174 piston events per period, 28 do nothing (power or line check fails when they run),
  and 17 pistons extend and retract in the same tick. A rewiring can meet every 3 gt wait and still fail on that order.
- The cut check shows that those power sources are needed. It does not test wait B (a piston landing) or the 15 gt figure.
