# Update relaying, the drive model, and ideas for 15 gt

Still **no 15 gt engine**. Marks: **[run]** checked with the engine, **[code]** read in
`engine/c/engine/umengine.h`, **[guess]** not tested.

## 1. How updates are relayed

An update reaches only the 6 neighbours (`notifyNeighbors`, 500). It goes further only when the neighbour is a piston whose own
action sends updates. You are right.

| what happens | who hears it | mark |
|---|---|---|
| a piston sees power, queues its event (`checkForMove`, 542) | **nobody**. A retraction clears the extended bit silently (545) | run |
| extension runs (`tryExtend`, 548) | neighbours of the piston and of every cell a block left (positions 0..n for a line of n). Not around the far new cell | run |
| retraction runs (`pistonEvent`, 580) | neighbours of the base and head cell; if a sticky pulls, also of the cell 2 ahead | run |
| a block lands (`pistonTEUpdate`, 623) | itself and its 6 neighbours | code |
| sticky push and retract in one tick: what the retraction adds | base, head cell, cell 2 ahead and their neighbours | run |
| update next to a **head** (866) | passed to the base: an extended piston hears one cell further | run |
| event cancelled or line blocked | nobody, no relay | code |

- A relay costs 0 gt: the next event runs in a later batch of the same tick (`sendQueuedBlockEvents`, 455). Four hops in one
  tick **[run]**.
- The relay piston needs power when it is updated and again when its event runs (582-584). A retraction needs no power at either
  time. So relays can fix a missing **trigger**, not missing power.
- A push does not update its own piston as extended: the bit is set after the notifications (586-587) **[code]**.

## 2. What the search's drive gets wrong

`tools/agent/hyb.c` lets the engine's real event queue run. A due stroke happens where the wiring puts it, other effective
events are dropped, and only a due stroke that nothing made happen is forced. On the 18 gt engine with its real timing it needs
**0** interventions, like the search's score **[run]**.

best48, per 15 gt **[run]**:

| | search score | real order |
|---|---|---|
| strokes the wiring does not make | about 3 | 8 |
| distinct undue strokes (effective events) | 3 | about 13 (15 events) |

The gap stays when strokes are forced at the start of their tick instead of after the queue (`EARLY=`): forcing the search's 3
gaps early gives **more** interventions, forcing all 8 early still leaves 5 strokes per period without an event and about 11
undue events. So the 8 depends on the forcing policy, but real order is far from 3 and 3.

**Which gaps can a relay close?** (model coordinates)

| view | trigger only: a relay could help | power missing (alone or with the trigger): a relay cannot |
|---|---|---|
| search score | push (1,13,22) | push (1,12,24), retract (1,11,22) |
| real order | push (1,10,28) (1,13,22), retract (1,11,27) (2,10,28) | push (0,10,23) (1,11,27) (1,12,24), retract (1,11,22) |

**Relays alone cannot finish best48.** The power gaps need other timing, other motion or idea 3.

Other saved candidates, real order, 3 periods **[run]**: `3_3` same as best48; `second70` no-event 18, wrong-power 6, undue 76;
`2_3` does not drive. None is clearly better.

Differences found in the search's drive:

1. It orders the strokes of a tick by a free number (`pr`); the engine orders them by which update came first. I infer that a
   candidate at score 0 could still not run.
2. Dropped events never relay, and "extra" is judged after the tick, not when the event runs.
3. A trigger counts even if the event would do nothing (`wasSeen` ignores `eff`) **[code]**.
4. A queued retraction gets its extended bit back at once; in the engine that piston is pushable until the event runs **[code]**.
5. The lent redstone and hidden glass are visible to neighbours. `pure.h` (calls `tryExtend` directly, no fake blocks) changed
   nothing for best48 or the plain 15 gt timetable (48, 148), only an off-timing 18 gt case (72 to 78) **[run]**. A small fault.

`psearch.c` copies the same `drain` and `force`, so its results have the same faults.

**Fixes:** score with `hybrid()` instead of `score()`; drop `pr`; let chosen undue events run (running all of them wrecks the
machine **[run]**); use `pure_force`.

## 3. Ideas

1. **Search on the real order** (fix above). Why: no false progress, and order becomes something relays can set. The
   interventions count is a usable score (0 on the 18 gt engine).
2. **Relay pistons as the new parts** [guess]: plain pistons facing air. They move no cargo, so push lines do not grow. Cost:
   each needs its own power on and off every period, so it adds colour conditions. Use: a piston that pushes and retracts in one
   tick cannot trigger its own retraction, but a neighbour fired by its push can. Example: (3,11,6) in the 18 gt loop, which
   waits for its own head. Test: put a relay beside it and check power at both times.
3. **Wave order as a power switch** [guess]: a redstone block stops powering the moment its push runs. Two strokes that need the
   same cells to be redstone and glass can both be right in one tick if a relay puts a push between them. This is the idea aimed
   at the power gaps. Test: in `col.c`, take each condition's blocks at the wave where the event really ran and see which clashes go.
4. **Same-tick drop to deliver power** [guess for the use]: a sticky that pushes and retracts at once leaves its first block
   landed, 0 gt (597). For wait G, push the redstone into place this way and fetch it later. Test: add the stroke pair to the
   timetable and run the pure drive.
5. **Two engines side by side, a few beats apart** [guess]: each borrows redstone and updates from the other's phase, which one
   copy never has. Push lines stay the same. Test: double cargo and strokes in `colour.py` (x+4, time +6 or +9 gt), compare clashes.
6. **Block undue pushes on purpose** [guess]: an unwanted push is harmless if its line is blocked then (13th block, or an
   extended piston). The search counts blocked lines but never aims to make one. Test: line length and free end of each undue push.
7. **Move a piston while it should still retract** [code for the window, rest guess]: after its retraction is queued it counts as
   retracted, so a push running first can shift it. Risky: its head stays behind and is removed at the next update.

## Since this was written

Idea 1 is done (`tools/search/hsearch.c`, see [SEARCH_15GT.md](SEARCH_15GT.md)). The numbers above are from the first candidates.
The scripts this report used (`tools/agent/`, `col.c`, `psearch.c`) are not committed.
