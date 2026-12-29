# Docs: where to start (project halted 2026-12-28)

**Where we stand**
- Best real engine above 5 b/s: 5.333 b/s at **PL 16**, `search/suite/fm987_4in15_4in15_pl16.layout`. Nothing under 16 flies above 5 b/s yet.
- Best lead: Pingu's backward chain, 5.333 b/s at **PL 12**. It runs in our engine, but its two ends are open, so it is not an engine.
- No forward or sideways chain at 5.333 b/s found yet. Not ruled out.
- Nothing is running.

**First things to do when picking it up**
1. Close the back end of the chain with one extra pull from each of 4 different segments (`IDEAS.md`, A1). At least 6 segments.
2. Longer search for a forward chain with side step (0,1) or (-1,0) (`IDEAS.md`, B), and ask Pingu for one.

| file | what is in it |
|---|---|
| [IDEAS.md](IDEAS.md) | **all ideas, sorted, with their state and next steps** |
| [CHAINS.md](CHAINS.md) | Pingu's chains, how they work, the rule for closing a loop, the game rules for a search, how to run the search |
| [RING.md](RING.md) | closed rings from our own builder, why it is stuck at PL 16 |
| [DISCORD_IDEAS.md](DISCORD_IDEAS.md) | ideas from the two Discord talks and what became of them |
| [IMPORT_DIAGNOSIS.md](IMPORT_DIAGNOSIS.md) | older: why our rules refuse some machines that fly |
| `../PROGRESS.md`, `../BLOCK_BUILDING_PLAN.md` | the project as a whole, and the plan for the builder |

| patch | state |
|---|---|
| `ring_hooks.patch` | is in the code; take out with `patch -R -p1` |
| `flight_guide.patch` | not in the code: a guide for the builder that counts how long a machine flies |
| `update_tools.patch` | not in the code: engine that says who updates whom, and the tools `chainfind`, `closeit`, `chain`, `why`, `queue`, `moment` |

Pictures: `bedrock_ladder_pl15.png` (complete graph), `bedrock_two_chains_pl15.png` (its lower part, another version). Saved chains and layers: `../search/wave/`. Rings: `../search/ring/`.
