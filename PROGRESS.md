# Port progress: bedrock graph solver -> Java 26.3

Read this first when resuming. Source folders are READ ONLY:
- bedrock: `../BedrockSimu/FastFlyingMachineSimulatorMCBE` (builder = `tools/src/construct`)
- engine: `../Lean-MineCraft-Model/ai/engines/MC26.3/Core_tnt` (formerly `Core_slimestone`; never run its `build.sh` there)

## START HERE after a break (state of 2026-12-28)
**For the `> 5 b/s` at push limit 12 block-building roadmap, read [BLOCK_BUILDING_PLAN.md](./BLOCK_BUILDING_PLAN.md).**
**For faster than 5 b/s under push limit 16 (halted 2026-12-28), start at [docs/README.md](./docs/README.md): state, all ideas, next steps.**
All tests pass (`jsim` 14/14, `slimestone-tools` 17/17), nothing is half done in the code. First: `. ./env.sh`, build (see "How to use it"), look at `search/summary.md` if the user ran `./search.py`.

**What still needs fixing**
1. 4 imported machines move right but `Layout::broken` says they do not fly: `FM-1165` (18 gt, observer clock on same segment), `FM-1753` (12 gt, 36 pistons / moving-block order), `FM-1757.2` (6 gt), and `FM-2014` (6 gt).
2. `flyers/2in11_pl12_5s`: no start from rest found even with `export.rs::helped(t)` (10-piston 2-in-11 layout).
3. `A>B 3, B<A 3` scheduling: sped up ~2x via shared `raw_ways` cache in `schedule.rs` (`c=16: 6.23s -> 3.32s`, `c=17: 13.31s -> 6.33s`, `c=18: >15s -> 11.43s`); still grows fast with cycle length.
4. 4 newly-runnable `Core_tnt` catalog machines differ from fmdb (`FM-863`, `FM-903`, `FM-1789`, `FM-1998`): codecs match `Core_tnt` bit-for-bit; all 4 use `detector_rail`, which `Core_tnt`'s `detectorCheckPressed` turns off on landing when no minecart is present.

**What still has to be built (Java only)**
- `FM-1379` (7 gt, PL4): uses 2 pistons hitting segment 0 on tick 2 (`hold: -1` + `hold: 0`), outside the 1-piston-per-move graph model.
- Website Edit mode (WASM workers / local backend) if ever wanted; `.flyer` open/save/share and multiplayer are not ported.

**Wishes of the user**: sideways pistons are updaters, a part of how the builder makes a graph, never nodes or arrows. Other folders are read only. Short, simple answers.

## Plan
Keep the Rust builder (copies), swap the simulator for the C engine, rewrite the rule files for Java, time in gt.

| # | step | state |
|---|------|-------|
| 0 | Rust toolchain in `.toolchain/` (`source ./env.sh`) | done (only in this folder) |
| 1 | `engine/` + `jsim/`: C engine as a library (`Core_tnt`), push limit at run time, thread safe, timed starts, entity-aware `fate()` | done; 14/14 timing tests pass |
| 2 | timing measured: `jsim/tests/timing.rs` (14 tests) | done |
| 3 | rules: `physics.rs`, `behaviours.rs`, `ways.rs`, `column.rs` feeds, `schedule.rs`, `estimate.rs` | done, checked by building random graphs and flying them |
| 4 | seams: `export.rs`, `import.rs` on the C engine (steps back, independent updaters, lone-block segments, piston-moving-piston virtual segments, observer-watching-piston/moving-block snapshots, two-phase stroke tracking, `Kind::Lamp` + 4-gt turn-off snapshots) | done, tested (160/221 layouts, 156 flying, 0 wrong) |
| 5 | catalog of fmdb instead of bedrock's flyers: `catalog/`, `tools/src/catalog.rs` | done: 237 machines, 355 ways to fly, 353 files (`Core_tnt` blocks) |
| 6 | builder: graph -> blocks | done; every flyer is judged by the engine |
| 7 | explorer and command line tool `graph-construct` | done |
| 9 | updaters, pulses of no ticks, sticky pushers, steps back | done in rules/layout/text/export/import and updaters/steps-back/0t-estimator in builder |
| 8 | output: resting blocks + what starts them, at several places, push limit 12 | done; one trigger, or two some gt apart |

The full Bedrock-style viewer is ported into `web/` (vanilla ES module, offline) with toggleable node colors and bottom timing table:
`python3 -m http.server 8126 --bind 127.0.0.1 --directory web`, then http://localhost:8126. `target/release/site` writes its data (`web/data.js`, 167 machines) anew.

## How to use it
`. ./env.sh; cargo build --release --manifest-path tools/Cargo.toml --target-dir target`, then `target/release/graph-construct` (no arguments: help):
- `catalog [TEXT].. [--flat] [--most PL] [--fast BPS] [--check]`: the known machines; `--check` flies them here and compares with fmdb.
- `graph "A>B, B<A"`: graph -> machine. `evolve MOVES CYCLE`: looks for light ones by changing graphs. `explore FM-1189 10 1 OUT.layout`: makes a known one lighter.
- `fly FILE`: what the engine says, and how to start it. `convert FILE.layout OUT.txt`: blocks and start as text.
- `--strict` with any of them: only timings that work whatever comes first within a tick. The usual way also tries the others, as the engine judges every flyer.
- `./search.py [--hours 8] [--only 2in12]`: looks for light graphs on and on, no help needed; data in `search/graphs.tsv`, best in `search/best/`, table in `search/summary.md`.
- `py/update_catalog.py [FMDB]` copies the catalog anew. `target/release/trace FILE.layout`: the first piston that does not do what the plan says.
- Tests: `cargo test --release --manifest-path tools/Cargo.toml --target-dir target`, and in `jsim/` `cargo test --release --target-dir ../target`.

## Rules in short (all in gt; the reasons are in the module comment of `tools/src/construct/physics.rs`)
- `MOVE` 3, `OUT` 1, `BUSY` 4; retraction R = fire + 1 + `hold`. Pulse of an observer: hold 1. Power that the piston pushes away itself: hold 2 (`LOST`), as the landing head is the update.
- Quasi connectivity: the atom `Quasi` sits one lane BELOW the real block and powers pistons beside that place, without an update. `Under`: below the output of an observer, with update. `Eye`: the cell that an observer watches.
- Updaters (`Updater` in `layout.rs`): sideways pistons are NOT part of the graph. They move nothing and are no arrow, but a part of how the builder makes one: an
  updater rides and fires with the piston that it helps and updates it. A pusher that pushes its own power away then comes in in the tick in which it fires
  (`hold` -1, `ZERO`), not 3 gt later. The 6 gt machines that were looked at need that: take one updater out of FM-1388 and it flies in 9 gt. An updater may face any way.
- A forward sticky piston with a pulse of 2 gt or less is a normal push arrow (`Piston::leaves`). Its block lands when the piston comes in, so sooner:
  FM-1379 flies in 7 gt with it and in 9 gt with a normal piston.
- `Kind::Idle`: a piston that never fires (the engine for the way back) is cargo.
- `Layout::broken` wants ONE tick of the cycle from which it flies on and on (`goes_on`): a snapshot cannot say what came first within a tick. The search is stricter
  (`flies`: every tick), but for pulses of no ticks.
- v1 is strict: whatever comes first within a tick, it has to work. The C engine has the last word.
- v1 feeds: redstone beside / behind, redstone quasi, observer that faces the piston or the cell above it. No power through slime, no relays, no lightning rods.
- A push may be refused because another piston that rides on the load lands in the same tick, but later in it (`Layout::early`). 29 of 45 such machines
  flew all the same, so the tables allow it. The builder asks the engine about every new best (`real` in `build/search.rs`), and `Layout::broken` only listens to the engine:
  some flyers that `problems()` refuses fly, as a piston that goes in a tick early may do no harm.
- The least cycle of m moves is about 3m + 5 (2 in 11 and 3 in 15 only without `--strict`). Nothing waits in the game, so a graph only works with certain cycles (10 gt yes, 12 gt no): `graph` without CYCLE tries them in turn.
- Power that leaves frees a puller in the same tick, so a puller may not wait for the block that it pulls itself (`starts`, `wrong`), nor pullers for each other (`circular` in build.rs, `circle` in `problems()`).

## Tricky things (track each one)
| thing | bedrock | java | how the port deals with it | state |
|---|---|---|---|---|
| update order | random in a tick, so all orders must work | fixed, but depends on direction (24 known machines only fly in some of the 8 ways to turn and mirror them) | both orders must work, or the engine is asked | in the rules |
| budded pistons | none, power is looked at every tick | a piston only looks when a neighbour updates it | `starts` wants power AND a sure update; `budded`/`nudges` keep others from updating a piston that lost its power | in the rules |
| pistons update each other | no | yes: base, head and landing blocks all send updates | `nudges` | in the rules |
| fewer valid extensions | failed push tries again (angry) | failed push is lost | victim must be free when power comes (`late`) | in the rules |
| timings | 1 rt grid, move = 2 rt | gt grid, move = 3 gt, observer 4 gt after start, pulse 2 gt | named constants, words in gt | done |
| pullers that wait for themselves | cannot happen (power is looked at a tick later) | yes: no delay between power gone and retraction | see rules | in the rules, found in the engine |
| short pulses | n/a | sticky piston drops its block | a forward sticky piston is a push arrow that `leaves` its block (`On::Early`, `Source::early`) | rules + import + partial builder |
| sideways pistons | n/a | update other pistons | `Updater` (with optional independent `role`), not in the graph | done (builder + import + export) |
| quasi connectivity | none | power at the cell above also counts | more feeds, more wrong feeds | in the rules |
| conduction | slime and honey pass power | slime does, honey and glass do not | observer never faces its own glue in v1 | in the rules |
| lightning rod as power | yes | no | removed | done |
| symmetry | any turn around x | only the z mirror (QC and up/down differ) | `ALL`, `ROUND` in symmetry.rs | done |
| push limit | any | 12 | builder may go higher; `fly` and `evolve` say so, a machine is started with 12 | done |
| starting it | any | one update is not enough if two places act at once | `machine()` also tries two triggers some gt apart | done |

## Catalog against the engine here (`graph-construct catalog --check`, 355 ways to fly)
- 329 the same as in fmdb (293 exact, 31 not in all 8 ways to turn and mirror them, 2 with another start, 3 with a lower push limit: FM-1189 8/5, FM-361 11/10, FM-1182 12/11).
- 0 walls-as-glass (was 15 before `Core_tnt`). 2 too large to copy (>6000 blocks), 5 too much for the box, 15 differ from the catalog as fmdb also saw in 26.3.
- 5 differ from fmdb in 26.3: `FM-2001` (rises 9 in 153 gt), plus newly-runnable `Core_tnt` machines `FM-863`, `FM-903`, `FM-1789`, `FM-1998`.

## What it finds (`evolve`, 40 s each, from nothing; in `flyers/`)
| moves in gt | blocks per second | PL | lightest in the catalog from that speed on |
|---|---|---|---|
| 1 in 10 | 2.00 | 3 | 3 (FM-1738) |
| 1 in 9 | 2.22 | 4 | 4 (FM-1379, at 2.86) |
| 2 in 16 | 2.50 | 8 | 4 (FM-1379) |
| 2 in 14 | 2.86 | 9 | 4 (FM-1379) |
| 2 in 12 | 3.33 | 8 | 5 (FM-1786, sideways piston) |
| 2 in 11 | 3.64 | 12 | 10 (FM-1774, 4.00) |

1 in 8 or less: nothing. 3 moves: push limit 15 at best, too heavy for the game. All of about 400 machines that were built in this run fly in the engine.

## What is still open
1. `FM-1379` (7 gt, PL4) cannot be rebuilt by the 1-piston-per-move graph builder because it uses 2 pistons hitting segment 0 on tick 2 (`hold: -1` + `hold: 0`).
2. Importing: 160 of the 221 known straight flyers (`< 200` blocks) become layouts (8 before updaters), all move as predicted, **156** fly from a snapshot (0 predictions or speeds wrong).
   - Remaining 61 not imported (0 `"strokes do not explain"`, 0 `"block moves into another one"`, 0 `"redstone lamp"` after adding `Kind::Lamp`):
     - 44 sideways pistons that actually move blocks along `y`/`z` (out of scope for 1D `+x` `Layout`).
     - 6 pistons that fire empty once per cycle AND move blocks at another tick (`FM-408`, `FM-1175`, `FM-1740`, `FM-1740.2`, `FM-1782`, `FM-1785`).
     - 2 pistons with several victims (`FM-414`, `FM-414.2`).
     - 9 stop/loop (7 directional in `+x`/`z`-mirror, plus `FM-1768`, `FM-1789`).
     Run `cargo test --release --manifest-path tools/Cargo.toml --target-dir target --test import -- --nocapture`.
3. 4 newly-runnable `Core_tnt` machines (`FM-863`, `FM-903`, `FM-1789`, `FM-1998`) differ from fmdb in `catalog --check`.
4. "A>B, B>A" finds no timing at any cycle: a piston is only back 9 gt after its segment moved, and the other one pushes that again after 8 or less.
   `A>B 3, B<A 3` takes longer than 2 minutes.
5. `flyers/2in11_pl12_5s` has no known start from rest (4.8 million random tries with 2 to 4 triggers). `flyers/1in9_pl4_6s` has one now: three timed power pulses.

## Log
- 2026-12-28: read both projects. Rules sit in few files: `physics`, `behaviours`, `ways`, `schedule`, `export`, `import`.
  Known java machines for tests: `../Lean-MineCraft-Model/ai/testing/cases/fmdb *` (converted in `cases/`).
- 2026-12-28: rules rewritten, crate `slimestone-tools` compiles on `jsim`. First builds from a graph: `target/release/try "0>1 1, 1<0 1" 1 10`.
- 2026-12-28: `graph-construct` ported (`target/release/graph-construct`, new commands `graph`, `evolve`, `convert`; layouts are saved loss-free as `.layout`, see `text.rs`).
  First machines from a graph that fly in the C engine. Helpers write the real `export.rs` / `import.rs` in the scratchpad (`work_export`, `work_import`); only their own files get merged.
- 2026-12-28: exporter merged. `graph-construct fly FILE.layout` gives the engine's verdict. Real machines: what the rules still refuse, and why, is in `docs/IMPORT_DIAGNOSIS.md` (rules too careful, none wrong).
- 2026-12-28: catalog of fmdb copied and hooked in, timed starts, importer merged. Found on the way: `fate` has to wait until no block events are left before it
  compares states; a machine has to be flown in 8 ways to get fmdb's push limit.
- 2026-12-28: random graphs: before, up to 1 in 4 builds did not fly although the tables said so. All 16 were of one kind (`Layout::early`); then two more, pullers
  whose observer waits for themselves (`circular`), and those that wait through a segment that is taken along (`together`).
- 2026-12-28: checked for wrong noes. `fuzz` (1733 changed flyers): nothing accepted that fails, 33 refused that fly (31 loose glue). Rebuilding known machines from
  their timing found a real one: `Arrow::fit` tried only one lane beside a piston, "as they are all alike", which quasi connectivity makes wrong. Now FM-1738 is
  rebuilt with PL3, as the original (4 before). Test: `known_machines_are_built_as_light`.
- 2026-12-28: the estimator against 52 graphs that were built: `expected` is 1.1 off on average, 0.2 too high. Its numbers are still those of bedrock.
- 2026-12-28: updaters. The user: sideways pistons are only updaters, so not part of the graph. Checked: true for the straight machines that matter, and removing one makes
  its piston 3 gt late. The earlier note here that one sticky piston pushes AND pulls in FM-1743 / FM-1379 was wrong: no piston there does both.
- 2026-12-28: halted by the user (low usage) before "steps back"; all tests passed at that point. Next came the local page.
- 2026-12-28: `web/index.html` and `tools/src/bin/site.rs`: 103 machines (6 own, 97 of the catalog). Halted here.
- 2026-12-28: `search.py`, `evolve --log`, notes for a restart at the top. The user runs the search on their own.
- 2026-12-28: completed builder updaters (`FM-1388`, `FM-1787` rebuilt at PL8), steps back (`-1`, import 97/82 -> 108/93), 0-tick estimator (`schedule.rs`), full Bedrock-style viewer in `web/` (toggleable node colors + bottom timing table).
- 2026-12-28: added independent updater roles (`Updater::role: Option<Role>`, import 108/93 -> 126/111), replaced `Core_slimestone` with `Core_tnt` + block codecs + entity-aware `fate()` + regenerated catalog (`302 -> 329` matching, 0 walls-as-glass), added observer-watching-piston/moving-block in `export.rs::snapshot()` (`111 -> 116` flying: `FM-1786`, `FM-2016`, `FM-1756`, `FM-1757`, `FM-1763`). Regenerated `web/data.js` (137 machines). All tests pass (`jsim` 14/14, `slimestone-tools` 17/17).
- 2026-12-28: non-FM pass — confirmed `FM-863`/`903`/`1789`/`1998` codecs are exact (`detector_rail` unpresses on landing in `Core_tnt`); analyzed `estimate.rs::expected()` on `search/graphs.tsv` (bedrock MAE 0.861 vs refit 0.860, real gap is `moves=2` bias `-1.79` in `pl()`); added shared `raw_ways` cache in `schedule.rs` (~2x speedup on `A>B 3, B<A 3`); confirmed `2in11_pl12_5s` fails `helped(t)` too.
- 2026-12-28: added lone-block segments and virtual segments for pistons moving other pistons in `import.rs` (`126/116 -> 156/144`, 0 wrong; `web/data.js` regenerated to 167 machines).
- 2026-12-31 / 2027-01-01: `diagonal/` (engines in any direction); `speeds/` (missing fmdb speeds from rings of segments: `1 in T` 147/147 and `2 in T` 41/190 at push limit 12, `3 in T` none); catalog updated from fmdb `develop` `8458db5`. Simulator only.
