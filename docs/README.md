# Docs: where to start (updated 2027-01-01)

Push limits of machines: `PL12` needs 12 or more, `PL12#` exactly 12, `PL13-30` a range, `PL9.12.15` a set, `PL9-10.13-15` several ranges (`17+`: a last part with no end).
"Push limit 12" is a limit that was set, for the game or a search.

**Newest work, 2027-01-01 (stopped for the day)**
- [../speeds/README.md](../speeds/README.md): engines for fmdb's missing speeds at push limit 12: `1 in T` 147/147, `2 in T` 41/190, `3 in T` none (two fly at PL13).
  6 blocks per cycle: [../speeds/IDEAS-6.md](../speeds/IDEAS-6.md). Next would be the full `2 in T` run.
- The `catalog/` was updated from fmdb (develop, `8458db5`): 256 machines; `web/data.js` and `search/limits.tsv` were made anew.

**Where we stand on the 5 b/s goal (simulator only; nothing tested in the game)**
- Best real engine above 5 b/s: 5.333 b/s at **PL15**, 48 blocks (`engine_PL15_48` in `search/imported/`). Ours is `fm987_4in15` / `v2` at **PL16** (45 blocks, standalone `PL16.17.20.25.30`, 15 breaks).
- Best lead: samnrad's / Pingu's backward chain `backward4` (`yours`), 5.333 b/s with **PL12-37** (all-slime, 3+1).
- **2026-12-31 chain-starting engines, PL15/16 chain adaptation & `PL16` closed record** (in `From_Pingu/chain_starting_engines/`, with 35 round-trip verified `.litematic` files in `showcase/`):
  - **1-update engine starts:** every 4-in-15 engine family — including PL15 `e48` (underneath & side) and PL16 `fm987`/`v2`/`pat7`/`pingu46/987` (side, top, front) — has a quiet rest pose starting from a single block update.
  - **Chain-starts-engine (0 engine kicks, 0 adapters):** verified at `PL18-24` (900 gt, including 40-block sweep-by, 3-engine sequential cascades, 5-high vertical towers, cross-family cascades, and 1-block side adapters), `PL17-26` / `PL17#`, `PL16-28` (closed) & `PL16-25` (open), and `PL15-20` (open `yours` launching PL15 engine / 3-high tower into free flight). Passive launching of a full closed `N=3` machine fails (needs 4 updates on the exact same tick).
  - **All 10 `PL12#` chains adapted to PL15/16:** 1-block gate-widening (`13 b/l`) widened 6 of 10 chains into `PL14-40` (flat 2+2), `PL13-26`/`PL14-23`/`PL14-27`/`PL14-38` (diag-down 2+2), and `PL14-18` (flat 3+1); remaining 4 adapted to `PL15#`/`PL16#` via ballast. 15 zero-adapter engine starts verified on these chains (`PL15-40`, `PL15-38`, `PL16-38`, `PL15#`, `PL16#`).
  - **New closed `engine + chain + engine` records (900 gt, 4 in 15):**
    - **`PL16-28`** (`e48` front + 3+1 chain + `v2`/`fm987` rear) across `N = 4` (154b), `9` (224b), `14` (294b), `19` (364b); other `N mod 5` not found.
    - **`PL17-28`** (`271b` / `411b`) and zero-transient **`PL17#`** (`239b` / `384b`).
    - First closed **2+2** machines at **`PL22-38`** (flat) and **`PL22-27`** (diag-down), with **`PL16-26+`** 2+2 rear hooks; `3+1 -> 2+2` hybrid transition reached 1 block shy of cycle 0 at PL16 and full cycle 0 at PL17.
  - **PL15 hooks & closed search:** **`PL15-28`** front hook works (`e48m` pulling 24L 3+1 chain, breaking the old 24 gt limit); no closed `PL15` machine or tail cap found across all 27,618 3+1 shapes or split-segment 2+2 (`90/91` cycle 0, weight-feasible).
- **2026-12-30 chain work** (`From_Pingu/Chains_work/`, code in `From_Pingu/Chains_work_code/`):
  - **6 `PL12#` chain-to-chain joins** + **4 standalone new `PL12#` 2+2 repeating chains** (`15` diag up, `3` diag down, `11` diag down, `13` straight).
  - **Hooked backward chain**: `fm987`/`pat7` pulls 24 layers (`PL16-18.20.22`, tail stalls 12 gt/layer).
  - **Closed `engine + N-layer backward chain + engine`** (`chain_tracted/`): **18/18 lengths for `N = 3..20`** pass 900 gt at 4 in 15 (`PL18` for `N ≡ 4 mod 5`, `PL20` others).
  - **3+1 forks (finished)**: `branch_{32,85}` and separating `fork_apart_{416,long}`, all **`PL17-19`**.
  - **2+2 forks (`PL12#`, negative)**: 0 working forks found across `forkit`, `forkb..e`, `once`, and `once_fixed`.
- No forward or sideways chain at 5.333 b/s found yet. Not ruled out.
- **2026-12-31 PL12 feasibility audits & searches (simulator only; details in [IDEAS.md](IDEAS.md)):**
  - **0-tick sticky-piston instant teleportation (`{P_back, P_front}`):** verified a zero-updater 1-piston-triggered unit in `jsim`, but `finalTick()` only teleports 1 block (still `1.0` shot/piston, no total piston savings) and grafting onto `fm987`/`e48` cannot reach PL12 (makes `seg 2` heavier, `16 -> 17`).
  - **2 parallel backward `PL12#` chains (Neon red-team audit — NO-GO at PL12):** slot-by-slot ride conservation forces `PL >= 14` (`d=2,3`) or `PL >= 15` (`d=1,4`), shrinking end bodies breaks `PL12#` gate refusal (`13 -> 12`), a resting-partner `Q2` conflict hits all `d in {1..4}`, a mod-5 theorem kills `b=8` helper caps, and horizontal `+X -> -X` turns collide/QC-cross (`dz = 3..4`). Also verified `branch_32`'s parallel arms alone run at `PL12` (the `PL17` came from the 7 fork-joint blocks; dropping either RS from Arm B breaks it even at PL12).
  - **Exhaustive single-connected-body forward (`+2`) & sideways (`+1`) `PL12–14` search (12 cores):** 0 verified chains up to `g <= 8` (`b <= 10`) across all `2+2`, `3+1`, `1+3`, `4+0`, rigid, and multi-layer-carrier modes + ~3.9M mutations (best near-misses: `17/48` forward `PL14`, `30/48` sideways `PL14`, `14/48` sideways `PL13`, `3/48` forward `PL13`); forward's 1-block inter-layer gap forces a 3-block Z-bridge (`>= 8 glue + 2 RS = 10 -> PL14`). Still open: mixed Slime+Honey / split bodies, `L_even != L_odd`, or `g=9 + 1 RS` (`PL14`).

**First things to do when picking it up**
1. Solve a `PL15` split-segment 2+2 rear hook + `3+1 -> 2+2` transition (or find a `PL15` engine with a `<= 12` rear segment) to close `engine + chain + engine` at `PL15`.
2. For `PL12–14` forward/sideways chains: search outside connected single-body `g <= 8` (mixed Slime+Honey / split bodies, `L_even != L_odd`, or `g=9 + 1 RS`), or check non-chain `6+`-segment / `5.185 b/s` (`7 in 27`) / vertical designs (`IDEAS.md`, B & D).
3. Test the exported Version 7 `.litematic` showcase files in Minecraft Java 26.3.

| file | what is in it |
|---|---|
| [IDEAS.md](IDEAS.md) | **all ideas, sorted, with their state and next steps** |
| [CHAINS.md](CHAINS.md) | Pingu's chains, how they work, the rule for closing a loop, the game rules for a search, how to run the search |
| [RING.md](RING.md) | closed rings from our own builder, why it is stuck at push limit 16 |
| `DISCORD_IDEAS.md` (kept out of git) | ideas from the two Discord talks and what became of them |
| [IMPORT_DIAGNOSIS.md](IMPORT_DIAGNOSIS.md) | older: why our rules refuse some machines that fly |
| `../PROGRESS.md`, `../BLOCK_BUILDING_PLAN.md` | the project as a whole, and the plan for the builder |

| patch | state |
|---|---|
| `ring_hooks.patch` | is in the code; take out with `patch -R -p1` |
| `flight_guide.patch` | not in the code: a guide for the builder that counts how long a machine flies |
| `update_tools.patch` | not in the code: engine that says who updates whom, and the tools `chainfind`, `closeit`, `chain`, `why`, `queue`, `moment` |

Pictures: `bedrock_ladder_pl15.png` (complete graph), `bedrock_two_chains_pl15.png` (its lower part, another version). Saved chains and layers: `../search/wave/`. Rings: `../search/ring/`.
