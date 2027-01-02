# How 1.5 "slimestone" works

Flying machines and moving wiring without slime blocks. Rules are from the engine's code (`engine/c/engine/umengine.h`,
functions named below) and small runs. The C engine is trusted to match the game.

## 1. The idea

There is no slime, so nothing drags its neighbours along. A piston moves **one straight line**, and a sticky piston pulls
back **one block**. A machine therefore moves in pieces: each row or column is shoved by one piston, and the shove sets up
the next one. The parts are:

| part | job |
|---|---|
| piston | pushes a line, can itself be moved while retracted |
| sticky piston | pushes a line, pulls one block back |
| redstone block | power that can be carried by a piston |
| glass (any solid block) | spacer, so that one push moves several things at fixed distances |

Because pistons and redstone blocks are both movable, the machine can carry its own power and its own pistons.

## 2. What a piston can move (`canPush`, `canExtend`)

- At most **12 blocks** in front of it. 13 and nothing happens.
- Movable: glass, redstone block, **retracted** pistons.
- Not movable: extended pistons, piston heads, blocks in flight, obsidian, block entities, anvils.
- The line is checked when the piston gets power. If it is blocked then, nothing is queued: it needs a **new update** later.
- No side branches. Blocks next to the line stay where they are.

## 3. Power (`shouldBeExtended`)

A piston is powered by a redstone block:

- next to it on any side **except its face**, or
- next to the cell **above** it (the two-high rule, "quasi-connectivity", QC).

So a redstone block diagonally above, or two above, powers it. Glass does not carry power.
In a **top view** of a flat machine there is nothing above, so only direct side contact counts.
In a **side view** QC matters a lot.

A redstone block **in flight gives no power**. It stops powering when it starts to move and powers again when it lands.

## 4. Updates and "BUD"

Power alone does nothing. A piston looks at its power only when it **gets a block update** (`checkForMove`): something
next to it changes, or it is placed by a move that just ended.

So a piston can rest in a "wrong" state:

- powered by QC but still retracted, or
- unpowered but still extended,

until a neighbour changes. This is a BUD (block update detector). Resting machines are full of them: the drawing of a
machine is not "what the power says", it is what the last update left. **Starting a machine = giving the right update.**

## 5. Timing

Order inside one game tick (`serverTick`): scheduled ticks, **piston events**, entities, **blocks in flight**.

| step | when |
|---|---|
| a piston sees power, queues an event | at the update |
| the event runs, blocks start to move | same tick if the update came before the event phase, else next tick |
| blocks land | 2 ticks after they started |

From a hand-placed redstone block: start at tick 1, land at tick 3. Landing makes updates, which queue the next pistons;
those start on the next tick. So a chain costs about **3 gt per step** that waits for a block to land.

The event checks power again. If the power is gone by then, the extension is cancelled.

When a piston retracts, the base changes to "retracted" at once, before the event runs.

## 6. Short pulses

If a sticky piston loses power **while its push is still in flight**, the pushed block is put down at once and **not pulled
back**. The piston retracts empty. This is how a sticky piston "throws" a block one cell away (`pistonEvent`).

If it retracts **in the same tick** it pushed, the block directly against the piston head is solid at once (no 2 gt flight; the rest of the line still flies) and can power or
fire in that tick. A plain piston does not do this: only its arm goes away.

## 7. Moves the machines use

| move | how |
|---|---|
| push a line | power a piston; redstone and pistons in the line arrive at new places and power or update others |
| pull one block | cut the power of an extended sticky piston and update it |
| start a retraction from far away | move a block next to a BUD piston |
| stop powering | push the redstone block away |
| power around a corner (side view) | QC: redstone next to the cell above |
| block a piston on purpose | an extended piston in the line cannot be moved, so the push waits for it to retract |

The last one matters for order. In `bridge_2way`, row A cannot be pushed until row B has moved the redstone block that
holds a piston in row A extended. B first, then A works. Both in the same tick leaves A stuck.

## 8. The patterns in `source_understood`

| pattern | example | principle |
|---|---|---|
| two-way mover | `bridge_2way` | mirrored pistons; either end can shift the middle by 1, and it is reversible. Repeats every 9 columns |
| cascade (staircase) | `downwards_extension_small`, `_big` | each row's move puts a redstone block or update on the row below |
| reverse wire | `backwards_wire` | pushed at the right end, each group updates the group to its **left** |
| delay line | `delay_circuit` | pistons fire one after another; push B to reset the pistons. The whole thing ends 1 block further on |
| flyer | `V1_5_24gtEngine`, `V1_5_18gtEngineStartTimings` | a closed cascade: the last step rebuilds the first, one block further. 24 gt and 18 gt per block |

## 9. How to read a new machine

1. Which pistons are extended without power, or powered but retracted? Those are the loaded BUDs.
2. Which single push or update reaches the first of them?
3. For each push: list the line (12 blocks or fewer, stops at air, nothing immovable in it).
4. Where do its redstone blocks land, and which pistons are next to them or next to the cell above them?
5. Which pistons get an update from it? Only those react.
6. Check with `tools/show.py DESIGN trigger.txt -a` (every tick).

## 10. Not covered here

Rails, TNT, falling blocks and minecarts exist in the engine and are not used by these machines. No redstone dust,
repeaters, torches or observers in the engine.
