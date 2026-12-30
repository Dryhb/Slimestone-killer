# Handover: fork on a 2+2 chain (halted 2026-12-30)

Simulator only. Nothing here was tested in the game.

## Goal
One 2+2 trunk that drives two 2+2 arms going in different directions, at push limit 12, so that the 2+2 links of `../chains_joined/` can be hooked on the arms. Cutting one arm should leave the other running.

## State
**No working 2+2 fork. Not proven impossible.** So there is no PL value for one. All searches were done at push limit 12.
The 2+2 chains are PL12# (see `../chains_joined/NOTES.md`), so a fork at a higher limit would need other chains.
The 3+1 forks (PL17-19) are a separate, finished result: see `README.txt` here.

## Words
- F = fork layer, T-1 = last trunk layer, A1 / B1 = first layer of each arm. P1, P2 = pullers, U1, U2 = pushers.
- Slot = 3 gt, 5 slots per cycle. A layer rests in slot 0 and moves in slots 1 to 4.
- A 2+2 layer is 8 blocks and carries 4 pistons: every stroke is exactly 12.
- "Wrong push" = a powered piston that must be refused, so its push has to weigh 13 or more.

## Worked (pieces only)
| what | evidence |
|---|---|
| Paper rules: wrong pushes 13 or more, last push of a layer 12 or less | all 16 pure 2+2 chain types pass, and the engine runs them 35 of 35 moves (`pcheck`) |
| F of 6 blocks or fewer holding two arms that each pass the rules alone | 336 fork layers (with piston places) with the strict contact rule, 556 without it. Paper only |
| "Pulled once" layer A1 (one pull, three pushes) on a normal F | in the 3 machines read through to t9 its moves come on time; the arm still fails at A2 |

## Failed
| attempt | result |
|---|---|
| Second arm on an unchanged F | impossible: 14 blocks in one slot, 13 in the next |
| F of 6 or less, all neighbours unchanged (`forkit`) | 0 candidates, full listing. With F up to 8: 10,240, none works |
| Trunk and arm A unchanged, B1 special (`forkb`) | arm A's first layer sits where arm B's pullers must be |
| Trunk unchanged, A1 and B1 special (`forkc`, `forkd`) | no F holds two arms that each stand alone. Best run: trunk 31, A 12, B 13 of 35 |
| T-1, F, A1, B1 all special (`forke`) | every fork + trunk breaks at least one rule. Same counts with larger caps and another seed, and without the contact rule |
| Arms on different timings (MIX=1) | same blocker |
| One extra plain block in F (GLASS=1) | same blocker |
| Allowing 1 rule break | 112,192 engine runs, best 12 moves in any part |
| Allowing 2 rule breaks | best 29 / 10 / 14 and 16 / 15 / 22 of 35 (trunk / A / B). **Sampled: 118 of 1,252 fork layers** |
| Pulled-once arm (`once`), all 4,116 glue shapes, 6.76 million arms, no filler | 0 pass the final rules. Before the last rule: 96 passed, best 3 of 35 moves |

**The blocker (4 special layers).** In slot 4, A1's or B1's last pusher must move its layer, but that layer or its pullers run into the pistons of T-1: 24 or more blocks instead of 12. In all 30 machines traced, `A1.U2` does not fire at t3 and `T-2.P1` does not pull.

**The blocker (pulled-once arm).** A2's push in slot 3 has to move 14 blocks or more. It already carries 7 + 4 + 1 = 12, and it drags one more piston of its own and one or two of F's.

## Withdrawn claims
- "231 complete forks with a clean check" (first update): the check lacked the 12-or-less rule. With it: none.
- 29 / 10 / 14 is not a near miss with independent arms: arm B's pusher drags a piston that arm A needs.

## How far to trust this
- Everything above is **my claim**; nobody else re-ran it. The engine decided the move counts; the "0 candidates" results are paper listings.
- The listings assume: glue of 6 blocks or fewer per special layer, the two known 2+2 timings, the 16 known chain types, only the named layers special.
- In `once`, redstone is limited to 2 blocks in A1, and A2 is at most 7 blocks.
- The rules were tested on the 2+2 chains only. The rules inside `once` have no such control yet: **do that first**.
- Not finished: `once` with filler blocks (stopped at the halt, no result), GLASS=1 with an open trunk front (stopped). Not run: GLASS=1 with MIX=1.

## Next steps
1. **Try arms made of 3+1 layers.** NOTES.md lists chain "yours" (one pull, three pushes, PL12-37). That is the pulled-once arm, already running at push limit 12. Idea: F stays a normal 2+2 layer and each of its two pullers feeds one 3+1 arm. Not tried. The arms would then be 3+1, so the 2+2 links would not fit them.
2. Control for `once`: write a known chain in its format and check that its rules let it pass.
3. `once` with filler: `FILL=1` (last line of `restart/search/run4.sh`).
4. If a single pulled-once arm runs: put two on one F, then check long chains, limits 11 and 13, and cutting the trunk and each arm.

## Restart
All in `restart/` (3 MB, no build folders). The copy was built once and `pcheck` and the tracer ran from it.
```
. /home/dryhb/Documents/MC/AI/Slimestone-killer/env.sh
cd restart/search && taskset -c 5-9 cargo build --release --offline -j5      # check the core limit first
target/release/pcheck                                                        # control: 16 lines "engine [35, 35, 0]"
mkdir -p out && CAP=1000000 target/release/once 400 5 17 12 1 out            # SECONDS THREADS LAYER LIMIT SEED OUTDIR
MIR=0 FREE=1 SECS2=280 target/release/forke 290 5 17 6 6 6 12 20000 7 out    # SECONDS THREADS LAYER MAXF GLUE TRIES LIMIT PAIRS SEED OUTDIR
cd ../tracer && cargo build --release --offline -j5
cd .. && python3 show.py machines/best_trunk_29_10_14 0 12 17 12             # FILE T0 T1 LAYER LIMIT: every stroke
python3 why.py DIR N T                                                       # what A2's pushers would move at tick T
```
- Run the search programs from `restart/search` (they read `pure_1.txt`, `pure_2.txt` there).
- `forke` switches: `CT=0` contact rule off, `MIX=1`, `GLASS=1`, `EFREE=1` open trunk front, `G3=n` rule breaks allowed. In `runs*.sh` make the `o_*` folders first if you change names.
- `machines/`: `.txt` blocks, `.lab` arm (0 trunk, 1 A, 2 B), layer and part of each block, `.kicks` the pistons to start. In the `pulled_once` files, A1's three pushers are 302, 303, 304 (slots 2, 3, 4).
- `logs/`: shortened outputs. `once5` is the final pulled-once listing, `r_big` and `r_ct0` the final `forke` ones.
- `fork_3plus1/`: scripts of the PL17-19 fork, kept for reference; they still point at the old scratchpad paths.

## Update (2026-12-30, Helium subagent, 8 cores)
- `pcheck` control: 16/16 pass (`engine ([35, 35, 0], [35, 35, 35], 12)`).
- Found 2 bugs in `once.rs`'s `wrong()`: missing `must` filter from `f5.rs`, and `most` hardcoded to 12 instead of `f5.rs`'s 12/13 rules. Fixed in `restart/search/src/bin/once_fixed.rs` (`CTRL=1` passes 16/16 with `keep_p2`; `once_ctrl.rs` also added).
- `once` with `FILL=1` (`restart/logs/once6.txt`): 4,116 shapes, 6,763,632 checked, **0** runs.
- `once_fixed` no filler (`restart/logs/once_fixed.txt`): 4,116 shapes, 6,763,632 checked, **0** runs (real blockers: `A1.302` hits 25–38, or removing `F.P2` drops `F.P1`/`U2` to 11–12). `once_fixed` with `FILL=1` **not run yet**.
- Finished `forke` runs (`restart/logs/r_MIX=*GLASS=1*.txt`):
  - `MIX=0 GLASS=1 EFREE=1`: 219,264 fork layers, 256 with trunk, **0** runs (slot-4 blocker 24–26).
  - `MIX=1 GLASS=1 EFREE=0`: 438,528 fork layers, 16 with trunk, **0** runs (slot-4 blocker 39|99).
  - `MIX=1 GLASS=1 EFREE=1`: 438,528 fork layers, 96 with trunk, **0** runs (slot-4 blocker 24–25).
- 3+1 `yours` arms on unchanged 2+2 `F`: won't fit at PL12 without redesigning `F` (needs 6 extra pushers).
