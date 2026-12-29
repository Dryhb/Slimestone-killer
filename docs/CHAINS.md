# Chains: Pingu's datapack joined with our own findings (2026-12-28)

Sources: `From_Pingu/chains-datapack.zip` (read only, not run in the game), `docs/chain_4moves_back_001.litematic`, `4push_PL11.litematic`, `discord2/14_pushlimit.litematic`.

A chain is a row of equal layers. Every layer is moved only by its neighbours and rests one slot (3 gt) after the one before it. It is no engine: its two ends are open.
An engine is a chain whose last layer is also its first one: a ring.

## The chains
"Shift": how much further along the flight the next (later) layer sits, with all layers at rest.

| chain | moves | speed | next layer sits | shift | blocks per layer |
|---|---|---|---|---|---|
| `backward` | 2 in 9 | 4.44 b/s | behind | -1 | 8 |
| `sideways` | 2 in 9 | 4.44 | beside | +1 | 12 |
| `forward` | 2 in 9 | 4.44 | ahead | +2 | 11 |
| `backward3` | 3 in 12 | 5.0 | behind | -1 | 12 |
| **`backward4`** | **4 in 15** | **5.333** | behind | -1 | **12** |
| 14_pushlimit A and B | 4 in 15 | 5.333 | behind | -1 | 14 |
| 4push (PL 11 at the front) | 4 pushes | 4.44 (4 in 18) | behind | -2 | 12 |

Shift and blocks of the datapack are worked out from the files. Run in our engine: `backward4` (from the litematic), 14_pushlimit, 4push. The other three were not run.

## backward4 runs in our engine: 5.333 b/s, no stroke over 12
- One layer: 5 slime, 2 redstone, 1 glazed terracotta, 3 pistons that push, 1 sticky that pulls. No honey: the layers lie diagonally, so their slime never touches.
- The litematic is a picture taken while it runs (steps 2 2 2 2 1). It starts if four strokes per five layers are queued in this order: b, N1, s, a.
  `search/wave/wave_back_pull1_push3_pl12.txt` has the blocks, the `.kicks.txt` beside it the pistons in their order. An ordinary update is not enough, as `a` then refuses.
- It runs until the front layer, which nothing pulls, holds the others up. Pingu's own version has outside pistons there (`backward4/t060` and so on).
- **Every layer gets its 4 moves from 4 different layers, one each** (measured). Layer i is pushed by i-1 (piston b), pulled by i+1 (the sticky s), pushed by i+2 (a, through piston b of
  layer i-1) and by i+3 (N1, through the terracotta). A higher number rests later and sits further back.
- Three tricks that make it light:
  1. a piston pushes the next layer **through another piston** that waits in front of it;
  2. the sticky pulls with a **0-tick** pulse, so it stands still for one slot only;
  3. a terracotta plate takes a push without sticking to anything.

## The rule for closing a ring
With m moves per cycle a ring has m + 1 links, and **their shifts have to add up to m**. (Or 2 (m + 1) links and 2 m, and so on.)

| moves | links | with shifts -1, +1, +2 |
|---|---|---|
| 2 | 3 | -1 +1 +2: one backward, one sideways, one forward |
| 3 | 4 | -1 +1 +1 +2 |
| 4 | 5 | -1 -1 +2 +2 +2, or -1 +1 +1 +1 +2 |

So a chain that only goes backward never closes: five links of -1 make -5, and it has to be +4. That is the 9 blocks that `RING.md` calls "climb".

## What a closed 4-move ring should cost (an estimate, nothing is built)
- Five backward4 layers: 60 blocks. The shifts have to grow by 9 in all.
- At the very least one block per shift: 69 blocks, 13.8 per layer: **PL 14**, if they spread evenly.
- At what Pingu's 2-move chains pay (8 to 12 and 11 blocks: 7 blocks for 5 shifts): 72 to 73 blocks, 14.5 per layer: **PL 15**.
- Both are below our best engine over 5 b/s (PL 16).
- That is for a ring of 5. **A much bigger ring can be lighter**: only its turns pay for the closing (dryhb's idea, see `IDEAS.md`).

## What did not work
- 4push at 15 gt: a row cannot fire while the piston that the row ahead just fired still comes in right in front of its glue. With even and odd rows that start in
  different lanes it makes one whole cycle at PL 12, then the second row refuses to start again. At 18 gt it runs on its own.
- A 4push ring from our builder: 12 tries, the lightest PL 23 on paper, none flies.
- Slime and honey in one segment for the builder: with no rule about glue at all it did not get lighter (16 to 19 against 15 to 18, 3 timings, 2 seeds each). So that is
  not where the weight is.

## Looking for chains by computer (`chainfind`)
All layers are equal, one slot later each, so one layer says everything, and one slot is enough to check: the pistons that rest fire, every other block moves exactly once.
**That alone is not enough.** These rules were missing at first, and nearly every layer that was "right on paper" stopped at once. All of them were found by comparing with the engine:
1. The power has to be there when the piston's turn comes, and it has to leave later in the same tick.
2. A piston only comes back in if something next to it tells it after its power left. Its own push cannot: the game marks it as out only afterwards.
3. A sticky updates its surroundings before it pulls. After the pull only the emptied cells do.
4. Pistons fire in the order in which things landed: the blocks of a stroke land in reverse order, and a piston that came back in lands as a block of its own.
5. Pistons that should not fire in this slot are told too when they land beside power. They must have been moved, or have lost their power, before their turn.
6. A piston asks at once whether it can push. If something straight ahead is still moving then, it is not queued at all.
7. A layer has to work twice in a row: some work only in every second slot.

With all rules the check accepts `backward4` and the 2-move forward chain. It is still not exact for the second slot, so the engine has the last word.

**How to run it.** The tools need a small change in the engine wrapper, so they are kept as a patch and tried on a copy of the project:

    . ./env.sh; mkdir -p /tmp/chains && cp -r engine jsim tools /tmp/chains/ && patch -d /tmp/chains -p1 < docs/update_tools.patch
    cargo build --release --offline -j6 --bin chainfind --bin chain --manifest-path /tmp/chains/tools/Cargo.toml --target-dir /tmp/chains/target
    search/wave/chainfind/find.sh /tmp/chains/target/release/chainfind 4 2 0 1 16 100 45 1 /tmp/chains/forward

The numbers: moves, shift, side step y and z, push limit, seconds to generate, seconds to walk, seed. Known good layers are in `search/wave/layers/`; `TEST="$(cat FILE)"` checks one.
Results so far and what to try next: `IDEAS.md`, part B.
