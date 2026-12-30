# Linking flying-machine chains: research notes (2026-12-30)

Simulator only. Nothing here was tested in the game. "Not found" means not found in what was searched, not impossible.
Push limits: `PL12` needs 12 or more, `PL12#` exactly 12, `PL13-30` a range, `PL9.12.15` a set, `PL9-10.13-15` several ranges (`17+`: no end).
"Push limit 12" is a limit that was set. "Same" means: every layer moves as often as in the reference run.

Marks: **[checked]** = I ran it myself. **[agent]** = reported by a search agent, not rerun by me.

## 1. The objects

- A **chain** is a row of equal layers. Each layer is moved only by its neighbours. Both ends are open, so it runs a few cycles and stops.
- A **ring** (an engine) is a closed chain. Closing is the goal; linking two chain types is the first step.
- All chains here: 4 moves in 15 gt (5.333 b/s if closed). A move takes 3 gt, so a cycle is 5 slots: 4 moves and 1 rest.
- Neighbouring layers are one slot apart: layer n rests in slot n mod 5. [agent]

## 2. The seven chains from samnrad

All are **backward** links (each later layer sits one block further back). "Flat" = layers stacked along x only.
"Diagonal" = also one block down per layer.

| chain | shape | per layer per cycle | push limit | 
|---|---|---|---|
| 0, 7, 9 | flat | 2 push, 2 pull | PL12# [checked] |
| 1, 2 | diagonal | 2 push, 2 pull | PL12# [checked: 0, 1, 2, 4, 7, 9] |
| 4 | flat | 3 push, 1 pull | PL12# [checked] |
| yours | diagonal | 3 push, 1 pull | PL12-37 (in 85 layers the two end layers already differ at 30; breaks at 38) [checked] |

- Largest stroke in all of them: 12 blocks. With the same start at push limit 11 almost nothing moves. [checked]
- Yours is the only all-slime one; the others alternate slime and honey.

## 3. The most useful finding: the push limit is part of the mechanism

Six chains **need** some pushes to be refused. A push of 13 blocks fails at push limit 12, and that failure is what keeps a piston waiting.
Above 12 the push goes through and the chain breaks. [checked: 0, 1, 2, 4, 7, 9 at every limit from 13 to 100, and samples to 1200]

- In chains 0 and 1 the first wrong push happens at gt 3. It weighs 13 because the body's glue also grips two blocks of the body in front,
  only while the gap between them is 1 (a "gate"). [agent]
- So a **lighter joint is not better**: if a wrong push drops to 12 it goes through.
- A joint therefore has two conditions: every wanted stroke is 12 or less, **and** every unwanted powered stroke is 13 or more
  (or meets an immovable block).

## 4. How two chains touch

- Only neighbouring layers touch, so a joint is one interface between two layers. [agent]
- 2+2 chains: a layer is a body of 8 blocks; between two bodies sits a seam of 4 pistons (2 pull one body, 2 push the other). [agent]
- 3+1 chains (yours, 4): each layer is pulled once by one piston (S), then pushed by three (A, B, C) in the next three slots.
  Firing order: C, B, S out, A, S back. The joint needs 6 push rides one way and 1 pull ride the other, plus the redstone. [agent]
- To line up two chains, match the **motion** (the slot in which a layer rests), not the layer number or x position. [agent]
- Only the original orientation and the left-right mirror run. Upside-down and quarter turns fail. [agent]

## 5. Results

**Straight to diagonal works (2+2, PL12#), but only with chain shapes found by search** (second round of the same day).
A search listing every repeating 2+2 chain of one class (a body of up to 7 glue and 8 blocks, plus 4 pistons per layer) found
chains 0, 1, 2 and the 7/9 seam again, plus 5 new shapes: 13 (straight), 11 (diagonal down), 15 (diagonal up), 3 (down), 5 (up).

| link | result |
|---|---|
| **chain 0 to 15** (straight to diagonal up) | works at all 5 phases [agent]; one case [checked] |
| **chain 0 to 3** (straight to diagonal down) | works at 3 of 5 phases [agent]; one case [checked] |
| **13 to 11** and **11 to 13** (straight and diagonal, both ways) | all 5 phases [agent]; one case each [checked] |
| 13 to 15, 11 to 15, 2 to 3, 2 to 5 | all 5 phases [agent] |
| 13 to 3, 11 to 3 | 3 of 5 [agent] |
| diagonal 1 to 2 and 2 to 1 | works, no extra blocks [checked] |
| flat 0 to 7, 0 to 9, 7 to 9, 9 to 0, 9 to 7 | works at all 5 phases [agent] |
| **chain 0, 7 or 9 with 1 or 2 directly** (all 12 cases) | no join. Direct seams complete within dx 3, dy 4, dz 2; two special bodies with about 60 ballast fillings each; best 21 to 37 of 38 to 61 moves [agent] |
| from 15, 3 or 5 back to a straight chain | none found [agent] |
| 4 and yours (3+1), both orders | no join [agent]; no single body fits 4 to yours |
| Pingu backward4 | its running version equals yours, 360 of 360 blocks [agent]; with chain 4 no join |

- 3+1 class listed the same way: chain 4, yours, and 3 new shapes (diagonal up, diagonal down, steeper straight). No 3+1 straight-diagonal link with one body. [agent]
- The new links ran with 57 layers in a larger box: every expected move around the joint for 51 gt [agent]. I ran the 20-layer files in the normal engine:
  they are PL12#: nearly nothing moves at push limit 11, and they break above 12. [checked]
- The front 8 layers of the chain 0 links are chain 0 block for block. [checked]

Rules that made the search work (each wrong push must be refused by contact) [agent]:
1. Rest slot: the body behind grips 2 or more non-glue blocks of the body in front, which makes 13.
2. Slot 1: the body's glue touches the side of one pusher of the seam in front, so a wrong push drags the whole chain.
3. The second pull piston gets power only through the cell above it in slots 1 to 3, so it gets no update and does not fire early.

About the 1 and 2 link: they have the same body and piston places, and differ in one pusher (sticky in 2, plain in 1) and in firing order.
The join holds in 1 to 2 at all 5 phases (with a different seam or start order for some), in 2 to 1 at 4 of 5. [agent]

## 6. What did not work, and why

| idea | why it fails |
|---|---|
| Cut both chains at the same layer index and glue the halves | layers of yours are not slices in x; some chains carry pistons and redstone at other indices |
| Line up by "same index mod 5" | the phase offset differs per chain |
| Link by block updates only | an update moves nothing, and each layer needs rides from its neighbour. About 40,500 placements of yours/4 without overlap: no join. Removing the 4 seam pistons from the 1/2 join drops it to about a quarter of the moves [agent] |
| Make the joint layer lighter | a wrong push that was refused now goes through (section 3) |
| Random edits of the best joints | stalls at partial scores |
| Score by counting matching moves | weak: it rewards halves that just run side by side. Better: start the joint in each of the 5 slots, run 2 slots, count wrong firings |

Typical failure of the best flat to diagonal joints: the first cycle is right, then the two pushers of the seam fire in the wrong order.
The early one should be refused at 13 blocks but weighs 11. [agent]

One small effect of pure power: in "yours then 4", one redstone block of chain 4 beside yours' last pusher, sharing no stroke,
makes that end last one slot longer. [agent]

Also useful: damage from an open end spreads 1 layer per slot from the front and 1 layer per 4 slots from the back,
which tells a real joint apart from the end effects. [agent]

## 6b. Branching (one chain into two)

**A fork works, PL17-19, not fully independent.** Trunk and both arms are backward4; files in `../chains_branch/`.

- Arm A is the chain going on. Arm B is a copy shifted by (-2, +2, +1), in honey so it sticks to neither. 7 extra blocks couple it to the fork layer. [agent]
- 85 layers, PL17-19: all layers of trunk, A and B move like the plain chain. From push limit 20 to 32 only two layers at the loose end of the trunk differ; 16 and 40 break. [checked] Cut trunk: both arms die. Without the 7 blocks: B dies. [checked, with the agent's engine copy with a bigger box]
- Cutting arm B harms nothing. **Cutting arm A breaks B**: they lie side by side, and A's redstone stays under a piston of B. [checked that B stops; cause: agent]
- Each arm needs its own kicks: the fork sustains a second chain, it does not launch it. [agent]
- Push limit 12 is impossible with unchanged layers: every stroke already moves 12, and the fork layer must also carry arm B's first puller (13). [agent]
- Push limit 13 to 16: none found in the family searched. All-slime arm B: none. 2-move chain: no fork found, partly searched. [agent]
- Next: arms that separate, with "cut arm A" part of the score; then lower the push limit.

**Arms that separate (same day, later).** `../chains_branch/fork_apart_*`.

- A link at push limit 17 turns arm B from "diagonal down" to "diagonal up": the arms drift 2 blocks apart in height per layer. [checked with the bigger-box engine]
- 85 layers, PL17-19 (every layer the same; from 20 to 24 only the last two layers of arm A differ; arm B breaks from 25; 16 breaks). Cut B at layer 5: A unharmed. Cut A at layer 5: B unharmed. [checked]
- Cuts of A closer to the fork (layers 8, 11, 14) still break B; the old fork broke at every A cut tried. [agent]
- B cannot outlive A for ever: A holds the trunk, and a cut chain stops from its loose tail, about 12 gt per layer. [agent]
- 3+1 shapes at push limit 17: yours and two other diagonal-up bodies run; one stored body each of the other shapes breaks. [agent]
- The link body needs a plain block (glass) in one cell; glue there sticks to arm A. [agent]

## 6c. Hooking a chain to an engine (5.333 b/s)

Files and limits in `../chains_hooked/`. [checked, engine copy with a bigger box; timing from the agent's run files]

- One added sticky piston on a PL16 engine gives the front layer its missing pull (layer 1 also needs 2 or 3 extra blocks on it): PL16-27, PL16-26, PL16-25 for the three hooks.
- The open tail stalls 12 gt per layer. Without the engine layer 1 stops after 15 to 18 gt.
- Engine + 3 layers + second engine behind flies as a whole: 144 blocks, PL20-25. The PL15 engine: no hook found. [agent]
- The tail stalls because the last layer's three push pistons need something behind them that carries them and moves off in the tick they fire. [agent]
- A small cap in place of the second engine: none found yet. [agent]

## 7. Closing a loop

From `docs/CHAINS.md`: with 4 moves per cycle a ring has 5 links, and their shifts must add up to 4
(backward -1, sideways +1, forward +2). Backward links alone give -5. So:

- at most 2 backward links, with 3 forward ones (-1 -1 +2 +2 +2), or
- 1 backward, 3 sideways, 1 forward (-1 +1 +1 +1 +2).

One forward link is not enough. Forward and sideways chains matter as much as the joints.
A ring that works at push limit 15 could only use links that tolerate it: of these seven, only yours.

## 8. Open questions

1. A machine with several links in a row, for example 13 to 11 to 13 to 11.
2. Three special layers at a joint (only sampled so far; the control did not pass, so that says nothing).
3. Let a body's redstone also power the seam of the joint.
4. A partner for yours that also runs above push limit 12.
5. Forward and sideways chains: their schedules and seams have not been analysed.

## 9. Files

- `straight0_to_diagonal_*`, `straight_to_diagonal_down`, `diagonal_down_to_straight`, `join_*`, `README.txt` (this folder): working links.
- `../chains_litematic/`: the original chains. `../chains_started/`: their engine starts.
- The search code is in the session's temporary folder and will not survive a cleanup.
