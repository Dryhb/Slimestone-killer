# Docs: where to start (updated 2026-12-30)

Push limits of machines: `PL12` needs 12 or more, `PL12#` exactly 12, `PL13-30` a range, `PL9.12.15` a set, `PL9-10.13-15` several ranges (`17+`: a last part with no end).
"Push limit 12" is a limit that was set, for the game or a search.

**Where we stand (simulator only; nothing tested in the game)**
- Best real engine above 5 b/s: 5.333 b/s at **PL15**, 48 blocks (`engine_PL15_48` in `search/imported/`). Ours is `fm987_4in15` / `v2` at **PL16** (45 blocks, standalone `PL16.17.20.25.30`, 15 breaks).
- Best lead: samnrad's / Pingu's backward chain `backward4` (`yours`), 5.333 b/s with **PL12-37** (all-slime, 3+1).
- **2026-12-30 chain work** (export bundle in `From_Pingu/Chains_work/`, code in `From_Pingu/Chains_work_code/`, gitignored):
  - **6 `PL12#` chain-to-chain joins** + **4 standalone new `PL12#` 2+2 repeating chains** (`15` diag up, `3` diag down, `11` diag down, `13` straight).
  - **Hooked backward chain**: `fm987`/`pat7` pulls 24 layers (`PL16-18.20.22`, tail stalls 12 gt/layer).
  - **Closed `engine + N-layer backward chain + engine`** (`chain_tracted/`): **18/18 lengths for `N = 3..20`** pass 900 gt at 4 in 15 (5.333 b/s). Best PL is **`PL18`** (`b1`/`diet_b`, `N ≡ 4 mod 5`: `4,9,14,19`); all others are **`PL20`** (`a2`/`diet_a`, `a0`, `b0`). Nothing found below `PL18` or with a small non-engine tail cap.
  - **3+1 forks (finished)**: `branch_{32,85}` and separating `fork_apart_{416,long}`, all **`PL17-19`**.
  - **2+2 forks (`PL12#`, negative)**: 0 working forks found across `forkit`, `forkb..e`, `CT=0`, `MIX=1`, `GLASS=1`, `EFREE=1`, `once`, and `once_fixed` (2 bugs found and fixed in `once.rs`; `once_fixed` with `FILL=1` not yet run).
- No forward or sideways chain at 5.333 b/s found yet. Not ruled out.

**First things to do when picking it up**
1. Lower the closed `engine + chain + engine` rear hook from `PL18` toward `PL17`/`PL16` (bigger bodies, fewer contact blocks, or 2-pull/2-push tail).
2. Run `once_fixed` with `FILL=1`, or try 3+1 `yours` arms with a redesigned fork layer `F`.
3. Longer search for a forward chain with side step (0,1) or (-1,0) (`IDEAS.md`, B).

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
