# Chain-Starting Engines & PL15/PL16 Chain Adaptation (2026-12-31)

> **Simulator only** (`big/jsim` and `huge/target/release/tr`, Minecraft Java 26.3 model). Nothing here has been tested in the game.
> All engines and chains run at **4 in 15 gt (5.333 b/s)** along `+z`.
> PL notation: `PL15#` = exact 15, `PL14-40` = inclusive range run, `PL18..24` = continuous inclusive range.

---

## Executive Summary

1. **Every 4-in-15 engine family has a quiet 1-update rest pose** (`engines/CENSUS.md`), including **PL15 `e48`**:
   - **`e48_q3` (48b, PL15)** has a **bottom Y-face trigger piston `(3,0,1)`** with 14 valid 1-update triggers. Because it sits *above* a moving chain, it starts cleanly with **0 engine kicks, 0 extra adapter blocks, and 0 push-limit overhead**.
   - Single-update rest poses were also found for `e48_q4` / `e48_bundle` (48b, PL15), `fm987_q4` & `v2_q4` (45b, PL16), `pat7_q0` / `pat7_q2` (46b, PL16), `fm987_os46` (46b, PL16), `pingu46` (46b, PL16), and `pingu987` (48b, PL16).
   - Across D4 rotations/mirrors around `+z`, only identity and X-mirror fly (quasi-connectivity depends on `+y`).

2. **Closed flying machines (`chain_tracted`) start stationary engines cleanly for 900 gt with zero PL overhead (`PL18-24`)**:
   - **Single immediate start:** `chain_tracted_N14_starts_e48q3_319b_PL18` (`319b`, `PL18-24`, 900 gt, all 319 blocks move exact `4 in 15`, 0 engine kicks, 0 extra blocks). Smallest closed: `N09` (`259b`, `PL18-24`). Lightest N14: `N14_diet` (`315b`, `PL18-22`).
   - **Arbitrary-distance sweep-by:** Verified up to `dz = +40` ahead (`chain_tracted_N14_sweep40_starts_e48q3_319b_PL18`, sits still 150 gt until the chain arrives, starts at `t=151`, `PL18-24`, 900 gt).
   - **Multi-engine cascades:**
     - **Along the chain:** 3× sequential cascade on `N19` (`475b`, starts at `t = 7, 22, 37`, `PL18-24`, 900 gt).
     - **Vertical engine-to-engine tower:** 5× `e48_q3` stacked vertically (`511b`, all 5 engines move `dz = 240` in 900 gt, `PL18-24`).
     - **Cross-family 0-adapter cascade:** `N14` → `e48_q3` → **45b `fm987_q4`** (`364b`, `PL18-24`, 900 gt; also `pat7_q0` and `e48_q4`).
     - **Direct 1-block riding adapters** (no `e48_q3` bridge): 1 `cyan_glazed_terracotta` starts **45b `fm987_q4`** or **`v2_q4`** (`317b`, `PL18-24`, 900 gt); 1 `redstone_block` starts **46b `pat7_q0`** (`318b`, `PL18-24`, 900 gt).

3. **Pure PL15 & PL16 open-chain escape-capable launches**:
   - **PL15 (`chain_yours` → `e48_q3`):** `chain_yours_escape_e48q3_288b_PL15` (`PL15-20`, breaks at 14) and **3-high vertical tower** `chain_yours_escape_tower_3x_e48q3_384b_PL15` (`PL15-20`, 144 engine blocks flying free after `chain_yours` stalls behind them!).
   - **PL16 (`engine_pulls_24_c` → `e48_q3`):** `pulls24c_chain_starts_e48q3_387b_PL16` (pure chain-layer-5 start at `t=40`, `PL16-25`, survives past tail stall).

4. **All 10 `PL12#` chains adapted to PL15 & PL16 — including a 1-block gate-widening breakthrough (`adapted_chains/RESULTS.md`)**:
   - Adding **just 1 block per layer (`13 b/l`)** on **6 of 10** `PL12#` chains widens their gate push from `13` to `19–42+`, turning them into wide-PL chains that run cleanly at **both PL15 and PL16 simultaneously**:
     - **Flat 2+2:** `new_13_straight_w1_PL14-40_b13` (`13 b/l`, **`PL14-40`** — flat 2+2 beating `chain_yours`'s `PL37` upper bound!).
     - **Diag-down 2+2:** `new_11_diagonal_down_w1_PL14-38_b13` (`13 b/l`, **`PL14-38`**), `chain_2_w1_PL14-27_b13` (`PL14-27`), `chain_1_w1_PL14-23_b13` (`PL14-23`), `new_3_diagonal_down_w1_PL13-26_b13` (`PL13-26` on 90L interior; loose end is sensitive at PL15+ on short 25L files).
     - **Flat 3+1:** `chain_4_w1_PL14-18_b13` (`13 b/l`, **`PL14-18`**).
   - Remaining 4 chains (`chain_0, 7, 9`, `new_15_diagonal_up`) have exact ballast adaptations at **`PL15#`** (`15 b/l`) and **`PL16#`** (`16 b/l`).
   - **15 verified 0-adapter, 0-engine-kick engine starts on the adapted chains** (`adapted_chains/engine_starts/`), including strictly pure (`mixed=0`, zero shared strokes!) launches:
     - Flat 2+2 `new_13_straight_w1` → **PL15 `e48_q3`** (`PL15-40`, `mixed=0` at PL15–16).
     - Diag-down 2+2 `new_11_diagonal_down_w1` → **PL15 `e48_q4`** (`PL15-38`, `mixed=0` everywhere) and **PL16 `pat7_q0`** (`PL16-38`, `mixed=0` everywhere), plus every other 4-in-15 engine family (`e48_bundle`, `fm987_q4`, `v2_q4`, `pingu987`, `pingu46`, `fm987_os46`).
     - Diag-up 2+2 `new_15` → `e48_q3` / `e48_q4` at `PL15#` and `PL16#` (`mixed=0`).

5. **Recursive full-machine (`engine + chain + engine`) startup diagnosis**:
   - On `chain_tracted_N03_a2` (`phase=12`, 144b), all 4 minimal updates work cleanly via 1–3 gt terracotta pokes (`144/144`), but delaying **any** single one by even `1 gt` breaks startup (`ok dt = [0]` strictly). Starting a full closed `N=3` machine therefore needs a synchronized 4-port launcher on the same tick rather than a single passive sweep.

---

## Folder Map

- `engines/` — `CENSUS.md` + 28 normalized `+z` `.txt`/`.kicks` engine rest poses across all 4-in-15 families.
- `chain_starts_engine/` — `RESULTS.md` + 20 verified `.txt`/`.kicks` pairs (`chain_tracted`, `pulls24c`, `chain_yours` escape launches, towers, cascades, 1-block adapters).
- `adapted_chains/` — `RESULTS.md` + 40+ adapted PL15/PL16 chain `.txt`/`.kicks` files + `engine_starts/` (15 verified 0-adapter starts on adapted chains).
- `hook_pl15/` — `RESULTS.md` + **first verified `PL15–28` front hook** (`e48m` pulling 24L 3+1 chain, `364b`, `max_stroke=15`); closed `PL15` not found across 100% of 27,618 shapes / split-segment / tail cap.
- `hook_pl16/` & `hook_pl16_allN/` — `RESULTS.md` + **NEW RECORD** closed `engine + N chain + engine` at **`PL16–28`** for the full `N ≡ 4 mod 5` family (**`N = 4` [154b], `9` [224b], `14` [294b], `19` [364b]**, all 900 gt) + zero-adapter `e48_q3` start from middle chain at **`PL16–28`** (other `N mod 5` not found).
- `hook_pl17/` — `RESULTS.md` + closed `engine + chain + engine` at **`PL17–28`** (`271b` / `411b`, 900 gt) and zero-transient **`PL17#`** (`239b`, 900 gt) + `e48_q3` start at **`PL17–26`**.
- `hook_2plus2/` — `RESULTS.md` + **`PL16–26+`** rear hooks on flat & diag-down 2+2 chains, first closed 2+2 loops at **`PL22–38`** / **`PL22–27`** (900 gt), `3+1 → 2+2` transition notes, and `pl15/` split-segment weight-feasibility findings.
- `showcase/` — **35 functional Version 7 `.litematic` showcase files** (all round-trip verified directly from `.litematic` in the simulator) + aligned `.kicks` + `README.md` index.
- `litematics/` — Earlier 29 `.litematic` exports.
- `code/` — Reproducible Rust (`big/jsim`) & Python search, verification, and litematic export scripts.

## Promising Next Steps

1. **Try closing at `PL15`** by scanning the remaining half (`13,809..27,618`) of wider-body 3+1 shapes with `e48` at both front and rear.
2. **In-game verification** of the exported Version 7 `.litematic` showcase files in Minecraft Java 26.3.
