# Why `problems()` complains about machines that fly (import of `cases/`, 2026-12-28)

`physics.rs` was not changed. "Tick t" is a tick of the layout (0 = first watched tick, t mod c). Lanes are (y, z).

## Result
8 layouts, 5 with no problem (25_9GT, FM-1179, 1180, 1183, 1189). 3 machines have 10 problems (there are no 8 such machines):
36, FM-1171, FM-1173. All 10 are (b): the machine works in the engine for a reason that the rules exclude. All three fly the same in the 4 turns and their z mirrors, each at 5 places (40 of 40 runs: same period and steps). So it is not the
position-dependent update order; where order matters, it is the queue order, which does not depend on place.

## Importer mistakes found and fixed (a)
1. **FM-1189, `Glue(0) and Eye(2)`.** The observer at (0,0) x1 sits between slime x0 (behind, segment 0) and slime x2 (ahead, segment 2); both move
   only at tick 11 by one stroke. The importer gave the observer to the front one, so it "watched another segment". It now goes with the glue at
   its eye if that moves like it. The problem is gone.
2. **0-ticks read as long holds (FM-1172, 1186).** The first version paired a retraction with the next cycle's extension (hold 8 or 11), which
   gave false arm and "cannot go along" problems. The strokes were compared as a set, so the replay check did not see it. Now such a machine is
   an Err, and the test compares strokes one by one and rejects a piston that acts twice in a tick.

## The model does not hold for four machines: 0-ticks (FM-1166, 1170, 1172, 1186)
physics.rs says a piston is out for `OUT` = 1 tick at least, and `Shot` cannot say "back == fire". In the engine a piston can extend and retract
in one tick: it has lost its power, and gets an update in that same tick after it has extended.
| machine | who takes the power away | also in that tick |
|---|---|---|
| 1166 | its own push (moves the redstone) | the piston whose head is next to it retracts |
| 1172 | its own push | the piston above retracts, its head next to it |
| 1170 | another piston's push (moves a redstone block next to it) | that pusher also retracts |
| 1186 | another piston's push (its own stroke moves no redstone) | a third piston retracts |
(Traces of the machines as given, not turned. Which update triggers the retraction was not traced; in 1166 and 1172 the neighbouring piston that
retracts in the same tick is the likely one.) This is a gap in the model, not an importer mistake.

## 36: an observer fired by what it sees (2 problems)
`Eye(1) at (0,0) x4 and Piston(1) at (0,0) x3`, and `piston 1 ... has no power at 3`.
- Piston 1 (pusher +x, lane (0,0)) rides with segment 0, which moves at tick 0, into the cell below the observer (lane (1,0), looks down, output up).
- Engine, watched cell / observer: before t1 the piston is moving there (progress 1), observer off; before t3 the piston is at rest and the
  observer is **powered**; t3: piston 1 fires (and pushes that observer away). It was off before and has not moved in the 4 ticks that the
  rules allow for a pulse (its own pulse is at 7, 8).
- So the move into the watched cell (tick 0) made it fire: powered during tick 2. It powers the slime above itself (its own segment), and that
  gives piston 1 quasi power (conduction through slime to the cell above the piston; the `Quasi(1)` atom at (1,0) already describes this).
- physics.rs only has `Eye` as a hazard ("whatever changes in the cell that it watches makes it fire as well") and only `On::Still`/`On::Pulse`
  power. A third source, "pulse 2 ticks after something starts a move into the eye", would cover it. Both problems are one mechanism.

## FM-1171 and FM-1173: the pusher's block event comes first (2 + 2 clashes)
| machine | problem | tick | flagged piston | power source | the pusher that takes it away |
|---|---|---|---|---|---|
| 1171 | `Power(0,Still) (0,2) x3` vs `Piston(0) (0,1) x2` | 3 | piston 0 | redstone beside it | piston 1 (1,2) |
| 1171 | `Power(1,Still) (1,0) x1` vs `Piston(3) (1,1) x1` | 9 | piston 3 | redstone beside it | piston 2 (2,0) |
| 1173 | `Quasi(0,Still) (1,2) x3` vs `Piston(0) (1,1) x2` | 3 | piston 0 | redstone, quasi | piston 1 (0,2) |
| 1173 | `Power(1,Still) (0,0) x1` vs `Piston(3) (0,1) x1` | 9 | piston 3 | redstone beside it | piston 2 (1,0) |

In each, the piston landed in the tick before beside a source at rest, so it has queued a block event. In the same block event phase another
piston moves both the source and the flagged piston. **Experiment:** between the ticks (the events are queued already) remove that pusher:
in all four cases the flagged piston then fires in exactly that tick. The removed pusher is diagonal to the flagged piston, so the removal's
neighbour updates cannot have caused the shot. In the real machine it does not fire, as the pusher's event runs first and the queued one then
finds no piston at its place. In all four the pusher also **landed before** the flagged piston (moving blocks of a stroke land in the reverse of
the stroke's list: 1171 ticks 0 and 6, 1173 ticks 0 and 6), so it was updated, and queued, first. So the outcome rests on the order of two block
events. It is the same in all 40 runs, but the rules demand "any order". Accepting it needs a model of the queue order; without one the rule is
right to be careful.

## FM-1171 and FM-1173: "has no power" at 6 (piston 0) and at 0 (piston 3) (2 + 2)
- `starts()` refuses them by the late rule: a pusher with a source at rest fails if the victim moved at `fire - MOVE` (`late(victim)`), and for
  1173 piston 0 also if the quasi source did (`quasi && holds.any(late)`).
- Engine: in tick `fire - 1` the piston, its source and the glue directly in front of it all land, and the piston fires at `fire`.
- **Experiment** (remove one block while it is still moving, before tick `fire - 1` ends):
  | piston | removed | fires at `fire`? |
  |---|---|---|
  | all four | the victim glue directly in front | yes |
  | 1171 piston 0 and 3, 1173 piston 3 | the redstone beside it | no (no power left) |
  | 1173 piston 0 | the glue **beside** it, lane (1,2); the redstone is one higher (quasi) | no |
  So the landing of the front block is not what matters. What counts is the last update that the piston gets: from the source beside it, or, for
  the quasi source, from the glue beside it, which lands after the redstone.
- Landing order in the stroke that brings them (ticks 3 and 9): the front block lands before the piston and the source; in 1173 piston 0 the order
  is front, piston, quasi redstone, ..., glue beside. So at that last update the block in the push line has landed.
- Why the other, still moving blocks of the stroke do no harm: `resolve` (engine/umengine.h) fails on a moving block only in the line ahead
  (`forward`); one beside or behind sticky glue is skipped (`isPushable` is false, so it is not added). Such a push can queue the block event, and
  the event, which runs next tick when all has landed, resolves again. In 1171 piston 0, for example, parts of the same stroke land after the
  redstone's update.
- So the rule's worry applies only to blocks in the line ahead, and to the case where no update comes after they landed. A sharper rule: a source
  and victim that land at `fire - 1` are fine if, after every block in the push line has landed, the piston still gets an update (the source
  landing beside it, or another block landing beside it). For one stroke the landing order is the reverse of its list, so it can be computed;
  for blocks of two different strokes it cannot without an order model.

## Verdict
(a) two importer mistakes, fixed. (b) all 10 remaining problems: rules stricter than the engine (observer by sight 2, block event order 4, late
rule 4). (c) no rule was seen to accept something that fails; but the premise "out for one tick at least" does not hold for the four 0-tick
machines above.
