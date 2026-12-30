# Rings: closed chains from our own builder

**State when halted (2026-12-28):** small rings fly (2 in 9 with PL10-17; 3 in 12 with 4 segments with PL19-31, see `DISCORD_IDEAS.md`), a ring at 5.333 b/s does not yet. Our builder makes segments that
are too heavy. The better way is now to close Pingu's PL12-37 chain: `IDEAS.md`, part A.

## Results
**First result (2026-12-28): the small ring flies.** 2 in 9 (4.444 b/s), 3 segments, 6 pistons, no updaters: PL10-17, `search/ring/2in9_pl10.layout`. **Not a record**: `search/suite/2in9_exp_pl8_25b.layout` (PL8, 8 pistons) was already there.
- All 8 seeds with pins (60,000 or 80,000 steps) came out at PL10 and fly; of 2 `_free` ones, one PL10 and one PL11.
- The riders are as worked out: 2 in every slot, none carried twice.
- The glue is not: 17 glue + 4 redstone, where the budget has 11 + 3. That is about 2 blocks per segment too many, and why it is PL10 and not 7.
- That PL8 flyer carries up to 3 riders per slot and the ring 2, and it is still lighter: at 2 in 9 glue decides, not riders.

**Second result (2026-12-28): 4 in 15 as a ring: nothing found, and that is inconclusive.**
- `ring_4in15_5s_pinned`: 5 seeds, 40,000 or 60,000 steps, nothing. One seed each of `_5s_free`, `_10s_pinned`, `ring_3in12_4s_pinned` and `_free`: nothing.
- Pistons, glue and power do get placed: thousands of complete layouts per seed (lightest push limit 15) pass the tables, then fail to fly in the engine.
- **Control**: the timing of the known PL16 flyer (`fm987_4in15_4in15_pl16`), built from nothing with 40,000 steps, also gives nothing (0 of 4 seeds). `3in12_pl12` comes back at PL12
  in 1 of 2 seeds. So this builder cannot judge a 4 in 15 timing from nothing with this effort, ring or not.
- Tried, no help: the shared redstone powers the late pistons (3rd and 4th move after the rest) up to 3 slots early, which `set_sharp` forgives. In a scratch copy I allowed one early
  slot at most: 4 seeds, nothing, and the lightest layouts went up to push limit 21. Flying 4 in 15 machines have 3 early slots too (5 of 16 pistons; the ring about 10 of 20), so it is no hard rule.
- Not known: why the layouts do not fly. My tracer compared which piston fires, and it also rejects machines that fly, so its counts prove nothing.
- Next: do not start from nothing. The names in the suite (`fm987_*`) suggest that our 4 in 15 flyers were grown from FM-987, not checked. So grow the ring from `2in9_pl10.layout`, move by move, or give the
  builder a score for how long a layout flies, where it now only gets yes or no.

**Third result (2026-12-28): three segments fly at 5.333 b/s, PL20.** Best above 5 b/s is still PL16 (`fm987_4in15_4in15_pl16`). From the user's bedrock graph (long arms, each segment pushes the next
and is pulled back by it, nothing to close).
- FM-987 rests in slots {4, 4, 3, 0}: that is three steps with the middle segment doubled, and the doubling makes 7 riders. Three segments that rest in slots 0, 1, 2 need 12 pistons and at least
  **5 riders** (integer program over all pistons the planner allows without shoves; the same program gives 7 for FM-987's rests and 2 for the small ring).
- `4in15_3s_pl20.layout`: 4 in 15, 12 pistons, flies. Loads 20, 19, 19: riders up to 7, and 13-14 own blocks. It came out of 1 of 4 finished seeds at PL25 and `explore` took it to 20, no further in 3 more runs.
- `3in12_3s_pl14.layout`: 3 in 12, 9 pistons (floor 4 riders), flies with PL14-15. Best at that speed is PL12.
- Pinned to assignments with only 5 riders: nothing found (6 sets, 2 seeds each). Four segments with four different rests (floor 5): 0 of 4 seeds, 200,000 steps, with the guide.
- Why not lighter: 12 pistons on three segments that all touch need 10-12 glue each. Push limit 12 needs 5 riders and 7 own blocks, so glue is the problem now, not riders.
- **First flight guide** (still in `docs/flight_guide.patch`: `DROP=20` alone): the builder keeps count of how many ticks a layout flies and may only lose 20% of that per step.
  3 in 12 with three segments, 60,000 steps: 4 of 4 seeds gave a flyer (one with an updater problem), without it 1 of 4. On the known PL16 timing, 100,000 steps: 0 of 5 with, 0 of 6 without, so no help seen there.
- Speeds just over 5 (7 in 27 = 5.185): a piston can fire twice, but 7 moves / 2 is still 4 pistons per segment. It only pays (3.5) if one piston works for two segments, which the tables cannot do yet:
  `Piston` has one victim. That is the user's idea of using blocks twice, and the next thing to try.

**Fourth result (2026-12-28): how pistons of different segments work together, and why builds fail.** User's idea: segments side by side whose pistons update each other. Measured in the engine:
- **It is how the flyers already work.** In the PL16 machines 7 of 16 strokes in are set off by a push of a piston of *another* segment (`FM-987` and `4in15_pat7` alike). One slot goes like this, all in one tick:
  the sticky piston goes out, that updates its partner; the partner pushes its segment, that updates the sticky; it comes in and pulls the other segment, that updates the partner to come in.
  Nothing in the flyers is set off by a head that has landed: these pistons are never out long enough.
- **A piston checks the push limit when it gets the update, not when it pushes.** Then its sticky partner, still in, hangs on the load as one more block. If that is over the limit it refuses, and needs another
  update once the partner is out. In 3,907 of 4,000 failed ring builds (one run, one timing that never flew) this happens, nearly always by exactly 1 block; in failed builds of timings that can fly 5-49%; in 7 flyers never.
- The most common fault with good timings is the order inside a tick: a piston is told to go, but a neighbour has moved its power away by its turn. The sticky piston of a pair has to go first.
- New guide in `docs/flight_guide.patch` (NOT applied, replaces the old one): `FINE=2 DROP=4 LACK=1`, and `AIM=15` to aim below the weight that it has. It counts the slots in a row that work from the best start. Flyers get 84-100%,
  failed builds 56% in the middle. 3 in 12 with three segments, 25,000 steps: 2 of 6 seeds, without a guide 0 of 6. `BESIDE=3` (tries places beside pistons of the same tick) showed no gain.
- `docs/update_tools.patch` (NOT applied): an engine that writes down what updates every piston, and `why` (flyers), `queue` (order in a tick), `moment` (refusals).

**Sharing parts and push limit between segments** (`tools/src/bin/share.rs`: changes blocks of a flying machine, knows no segments, runs all in the engine).
- A piston cannot move two segments in turn: blocks in one lane never overtake each other, so its head always meets the same block. What can be shared is power, passengers, and updates.
- All pairs of single changes close to each other, on all five PL16 machines: over 13 million machines, **none flies at push limit 15**. (For the bigger distances only a part of the pairs was done in the time.)
  Among the neighbours of two PL16 machines there is none that needs a redstone block that two segments carry in turn (also only a part of the pairs).
- Random search by single and group moves: also stays at push limit 16.
- Searches with the new guide (`AIM=15`), from both PL16 machines: 12 times `explore` (200 s each) and 8 rebuilds (60,000 steps): all push limit 16. The rebuilds of both machines end at the same loads
  (15, 14, 16, 13), so that design is at its end.
- Four segments with four different rests, with the guide, 80,000 steps, one seed each: 8 timings grown from the PL16 machines and 2 from nothing: nothing found. That does not prove much: from nothing this builder
  hardly ever finds a flyer at 4 in 15, also not for timings that are known to fly.
- **Bound**: with the words of FM-987 one slot has only 2 strokes for about 28 moving blocks, so push limit 14 at the very best. Push limit 12 needs other words, such as four different rests (3-4 strokes per slot).

## Background
Written 2026-12-28 from reading code and saved layouts, before that run. Checked then: slot arithmetic, the rule tables of `physics.rs`
for a row of rungs, and `Plan::new` for the timings (2 in 9, 3 in 12, 4 in 15 with 5 and 10 segments: all fine in less than 0.1 s, and no segment needs another glue than its neighbour).
The squeezer and the paired start ran for the first time in the result above.
Code: `tools/src/construct/ring.rs` (the reasons are in its module comment), `tools/src/bin/ring.rs`. Timings: `search/ring/`.

## Why 4 in 15 is stuck at push limit 16
At c = 3(m+1) nothing waits: every segment rests in one slot of 3 gt and every piston fires in one. If r of n segments rest in slot t, those that move carry
at least (n(m-1) + r) / (n - r) pistons each.

| words (slots in which the segments rest) | least riders of the heaviest segment |
|---|---|
| 4 in 15 as built so far: 4, 4, 3, 0 | **7** |
| 4 segments, all different | 5 |
| **ring of 5: 0, 1, 2, 3, 4** | **4** in every slot |

With one piston per move no squeezing gets below that 7: only other words do. (`ring --floor 4 4,4,3,0`.) Shoves and the teleporting pair of the plan are not in this count.

**Segment counts.** The best words for 4 in 15 have a floor of 4 riders with **5 or 10 segments only**. 3, 4, 6 to 9, 11 and 12 segments: 5 or more. 2: 7.
So `evolve 4 15 --segments 4-12` spends most of its time where it cannot get as light. For 3 in 12 the good counts are 4, 8, 12.

## The ring
- 5 segments, each rests one slot after the one before, and only moves with its two neighbours.
- Each move is a push by the next one or a pull by the previous one. Any split gives 4 riders, but only pushes at the 2nd and 4th move after the rest put **every** piston
  in a rung: a push and a pull side by side that update each other (no updaters) and share one redstone block on the pushed segment.
- The rung is not new: pistons p5 and p6 of `search/suite/fm987_4in15_4in15_pl16.layout` are one, and that flies.
- Budget per segment: 4 riders + 4 glue in rungs + 2 redstone + 2 glue to close the ring = **12**. No spare block.

## What can go wrong
- Closing the ring takes 9 blocks along x in all. Five rows of rungs need room around one place, so 1 or 2 more blocks per segment (push limit 13 or 14) is likely at first.
  Ways to win them back: a redstone block for two rungs, rungs that lie on their side (pull beside the push, same redstone block above).
- `c4_3in12_pl19` has the words of a ring, and is heavy. There all segments touch all others (4.0 own blocks per piston; FM-987 has 1.8), and an odd number of moves cannot
  be all rungs. So it does not test this idea, but it shows that glue decides.
- Order within a tick (read in `umengine.h`, not tested): in every slot the pull of a rung has to act first, then its push, then nothing else that the same
  segment powers. Blocks land in the opposite order of the push list, so what is closest to the block that was hit lands last. If a light ring does not fly, look here
  first (`target/release/trace`).

## What to run, when simulations may run again
Build once (the pinned timings need the new code), then the small ring first: 6 pistons, best so far at this speed is PL11, the budget says 7. What it means:
- **"nothing found"**: says nothing about the idea, it is the builder. Look at `--why`, other `--seed`s, and the `_free` file. (Many new graphs with pulses of no ticks end like this.)
- **needs push limit 11 or more**: compare glue and redstone per segment with the budget, that says what is too long.
- **flies below 11**: go on to 4 in 15.

    . ./env.sh; cargo build --release --manifest-path tools/Cargo.toml --target-dir target
    target/release/graph-construct build --timing search/ring/ring_2in9_3s_pinned.txt --why -o search/ring/2in9.layout
    target/release/graph-construct build --timing search/ring/ring_4in15_5s_pinned.txt --why -o search/ring/4in15.layout

`_free` files have the same words but let the builder choose the moves: the binary from before this change reads them too. `_10s` is two laps (10 segments), if five are too
crowded. `ring MOVES [LAPS] [--pushes 2,4] [--out DIR]` makes others.

## What changed in shared code
- `Timing::pins` (line `pin VICTIM push|pull SOURCE TICKS`): the very ticks of an arrow. `plan.rs` leaves out all other shares.
- Squeezer `rung`: takes a push and its pull out and puts both back together. It gets turns only for a timing with pins.
- `Builder::finish`: with pins, the other half of a rung is placed right after the first one. All other builds have the same random numbers as before.
- To undo: `patch -R -p1 < docs/ring_hooks.patch`, and delete the two `ring.rs`.
