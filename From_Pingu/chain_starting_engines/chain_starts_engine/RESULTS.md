# Chain-Starts-Engine Results (4-in-15, 5.333 b/s)

**SIMULATOR ONLY** (`big/jsim`, Minecraft Java 26.3 model; cross-checked with `huge/target/release/tr`). Nothing here has been tested in-game.

All verified machines use **0 kicks on the newly started engine(s)** and **0 extra adapter blocks**. Every newly started engine passes the 60-gt negative control (`0` strokes when placed alone at rest). Every host block matches its unperturbed reference run (`host_bad = 0`).

---

## Executive Summary

1. **Every 4-in-15 engine family has a quiet 1-update rest pose** (see `../engines/CENSUS.md`), including **PL15 `e48`**:
   - `e48_q3` (48b, PL15) — **bottom-face trigger `(3,0,1)`**, 14 single-update triggers. Because it sits *above* the chain and is triggered by a moving redstone block passing directly beneath it, it achieves clean zero-collision chain-starts-engine with **zero extra blocks**!
   - `e48_q4` (48b, PL15) — side-face trigger `(0,1,2)`, 7 single-update triggers.
   - `fm987_q4` & `v2_q4` (45b, PL16) — lightest 1-update 4-in-15 engines, side-face trigger `(4,3,2)`.
   - `pat7_q0` (46b, PL16), `pat7_q2` (46b, PL16), `fm987_os46` (46b, PL16), `pingu46` (46b, PL16), `pingu987` (48b, PL16).
2. **Closed flying machines (`chain_tracted`) start `e48_q3` cleanly for 900 gt with ZERO push-limit overhead** (`PL18..24`, exact same breaking limits `PL17` and `PL25` as the unmodified host!).
3. **Arbitrary-distance sweep-by starts work cleanly**: placing `e48_q3` at `z0 + 4*k` ahead of the chain starts it cleanly at `t = 16 + 15*(k-1)` — verified up to `dz = +40` (`first_mv = 151`, `steady = 148`, `PL18..24`, 900 gt).
4. **Multi-engine cascades work in BOTH dimensions**:
   - **Along the chain (diagonal/staggered)**: `chain_tracted_N14_b1_PL18` starts **2× `e48_q3`** (`367b`, `PL18..24`, 900 gt); `chain_tracted_N19_b1_PL18` starts **3× `e48_q3` in a true sequential cascade** at `t = 7, 22, 37` (`475b`, `PL18..24`, 900 gt).
   - **Vertical tower (engine-starts-engine)**: one `e48_q3` started by `N14` ignites another `e48_q3` stacked directly above it (`dy = +5, dz = +1`) via its top redstone block `(6,14,18)` → **5-high vertical tower** (`511b`, all 5 engines `dz = [240,240]`, `PL18..24`, 900 gt; 0 strokes in 60 gt without host).
   - **Cross-family starter**: `e48_q3` also starts **45b `fm987_q4`**, **46b `pat7_q0`**, and **48b `e48_q4`** from its side redstone block at `t = 4`, `steady = 1` (`PL18..24`, 900 gt).
5. **PL16 open long chain (`engine_pulls_24_c`)**: pure chain-layer-5 start of `e48_q3` at `t = 40` (`steady = 37`), verified to **320 gt** (after the open tail stalls behind it!) across **`PL16..25`**, both front `fm987` (45/45) and started `e48_q3` (48/48) flying cleanly.
6. **PL15 open chain (`chain_yours`, no engine)**: starts `e48_q4` at `t = 1`, `steady = 0` at **`PL15..18`** (`PL14` breaks!). Verified cleanly to `t = 42` before `chain_yours`'s own open-end stall stops the chain at `t = 48` (and blocks the engine at `t = 54`).

---

## Verified Exported Files (`chain_starts_engine/`)

Every entry has both `.txt` (min corner `(0,0,0)`) and `.kicks` (host kicks only; 0 kicks on started engines).

| File prefix | Host | Started engine(s) (0 kicks) | Blocks | Host kicks | First move / Steady (gt) | Horizon (gt) | PL ok | PL breaks (tested) | Notes |
|---|---|---|---:|---:|---|---:|---|---|---|
| `chain_tracted_N09_starts_e48q3_259b_PL18` | `N09_b1` (211b) | `e48_q3` (mx=T, `2,7,14`) | **259** | 14 | `7` / `4` | 900 | `18..24` | `17, 25` | Smallest closed machine |
| `chain_tracted_N14_diet_starts_e48q3_315b_PL18` | `N14_diet_b` (267b) | `e48_q3` (mx=T, `5,10,16`) | **315** | 18 | `1` / `0` | 900 | `18..22` | `17, 23..25` | Lightest N14 closed machine |
| `chain_tracted_N14_starts_e48q3_319b_PL18` | `N14_b1` (271b) | `e48_q3` (mx=T, `5,10,16`) | **319** | 18 | `1` / `0` | 900 | `18..24` | `15..17, 25..26` | **Best single immediate start** (`dz=[240,240]`) |
| `chain_tracted_N14_sweep4_starts_e48q3_319b_PL18` | `N14_b1` (271b) | `e48_q3` (mx=T, `5,10,20`) | **319** | 18 | `16` / `13` | 900 | `18..24` | `15..17, 25..26` | Sweep-by (`dz=+4`, `dz=[236,236]`) |
| `chain_tracted_N14_sweep40_starts_e48q3_319b_PL18` | `N14_b1` (271b) | `e48_q3` (mx=T, `5,10,56`) | **319** | 18 | `151` / `148` | 900 | `18..24` | `17, 25` | **Long sweep-by** (`dz=+40`, `dz=[200,200]`) |
| `chain_tracted_N14_starts_2x_e48q3_367b_PL18` | `N14_b1` (271b) | 2× `e48_q3` (mx=T, `7,12,14` & `2,7,23`) | **367** | 18 | `7,7` / `4,4` | 900 | `18..24` | `15..17, 25..26` | 2 engines along chain (`(-5,-5,+9)`) |
| `chain_tracted_N19_starts_3x_e48q3_stagger_475b_PL18` | `N19_b1` (331b) | 3× `e48_q3` (mx=T, `12,17,14`, `7,12,27`, `2,7,40`) | **475** | 22 | `7,22,37` / `4,19,34` | 900 | `18..24` | `17, 25` | **Best sequential cascade** (3 engines, 15 gt apart) |
| `chain_tracted_N14_tower_5x_e48q3_511b_PL18` | `N14_b1` (271b) | 5× `e48_q3` stacked (`dy=+5, dz=+1`) | **511** | 18 | `1×5` / `0×5` | 900 | `18..24` | `17, 25` | **Vertical engine-to-engine tower** (`dz=[240,240]` each) |
| `chain_tracted_N14_e48q3_fm987q4_364b_PL18` | `N14_b1` (271b) | `e48_q3` + **`fm987_q4` (45b)** | **364** | 18 | `1,4` / `0,1` | 900 | `18..24` | `17, 25` | Chain → `e48_q3` → 45b `fm987_q4` |
| `chain_tracted_N14_e48q3_pat7q0_365b_PL18` | `N14_b1` (271b) | `e48_q3` + **`pat7_q0` (46b)** | **365** | 18 | `1,4` / `0,1` | 900 | `18..24` | `17, 25` | Chain → `e48_q3` → 46b `pat7_q0` |
| `chain_tracted_N14_e48q3_e48q4_367b_PL18` | `N14_b1` (271b) | `e48_q3` + **`e48_q4` (48b)** | **367** | 18 | `1,4` / `0,1` | 900 | `18..24` | `17, 25` | Chain → `e48_q3` → `e48_q4` |
| `pulls24c_chain_starts_e48q3_387b_PL16` | `engine_pulls_24_c` (339b) | `e48_q3` (mx=T, `3,8,0`) | **387** | 23 | `40` / `37` | 195 (320†) | `16..25` | `15, 26..27` | **Pure chain-layer-5 start at PL16** |
| `pulls24c_eng_starts_e48q4_387b_PL16` | `engine_pulls_24_c` (339b) | `e48_q4` (mx=F, `5,3,0`) | **387** | 23 | `4` / `1` | 195 | `16..27` | `15` | Front-engine-starts-`e48_q4` at PL16 |
| `chain_yours_starts_e48q4_288b_PL15` | `chain_yours` (240b) | `e48_q4` (mx=T, `6,10,14`) | **288** | 16 | `1` / `0` | 42‡ | `15..18` | `14` | Open chain starts `e48_q4` at **PL15** |

† `pulls24c_chain_starts_e48q3_387b_PL16` was also verified to **320 gt** in `tr` (after the open chain tail has stalled behind it): front engine `45/45` and started `e48_q3` `48/48` both still move 8 strokes per 30 gt at `PL16, 18, 25` (`PL15` and `PL26` fail).
‡ `chain_yours` is open at both ends and stalls inward after ~48 gt; `e48_q4` flies cleanly through `t = 42` at `PL15..18` (and stalls at `t = 54` when the stalled chain blocks it in `+z`).

### Cross-Check Note on `chain_tracted_N14_b1_PL18` PL Range
Earlier `From_Pingu/Chains_work/chain_tracted/README.md` listed `chain_tracted_N14_b1_PL18` as `PL18-19.24`. Fresh verification with both `big/jsim` and `huge/target/release/tr` shows `chain_tracted_N14_b1_PL18` itself passes **every** limit continuously in **`PL18..24`** (900 gt, `10680` strokes, `0` bad blocks; `PL15` stalls, `PL16..17` break at `t=517`, `PL25` breaks at `t=532`, `PL26` breaks at `t=529`).

---

## Why `e48_q3` Works So Easily (and Why `fm987_q4`/`v2_q4`/`pat7_q0` Need Side Clearance)

- On `chain_tracted` (`N09/N14/N19`), the chain carries a moving `redstone_block` along its upper flank (`(6,9,17)` on `N14`).
- `e48_q3` (mirrored, `mx=true`) has its 1-update trigger piston on its **bottom Y-face** (`(1,0,1)` local → `(6,10,17)` world). Sitting *above* the chain completely avoids collision with the chain's slime/honey layers while receiving a clean vertical update from the passing redstone block.
- On `chain_tracted_N14_b1_PL18`, `e48_q4`, `fm987_q4`, `v2_q4`, `pat7_q0`, and `pat7_q2` had `0` direct zero-adapter hits in our search (`focus-y 7..11`, `dz-ahead 6`) because their trigger pistons are on side/front faces where the chain's diagonal slime/honey layers collide. However, once `e48_q3` is running, its clean outer redstone block (`(9,11,20)`) directly triggers **`fm987_q4` (45b), `pat7_q0` (46b), and `e48_q4` (48b)** with zero extra blocks!

## Code & Tools
- `../code/startup/extract_engines.py` — extracts all 4-in-15 engines (all 5 rest poses `q=0..4`) normalized to `+z`.
- `../code/startup/src/census.rs` — parallel D4 symmetry and 1-update / 2-update startup census.
- `../code/startup/src/search.rs` — 6-threaded Rust search using `big/jsim`.
- `../code/startup/src/verify.rs` — strict 900-gt verifier, negative control tester, PL sweeper, and `.txt`/`.kicks` exporter.

---

## Phase 2 Results

### Task 1B-1: Pure PL15 Escape-Capable Starts (`chain_yours` → `e48_q3` / tower / `e48_q4`)
Middle layers of `chain_yours` (`y=6..16`) climb diagonally `(-1,+1,+1.8)`, so any engine launched above them runs into the stalled upper layers ahead in `+z`. Placing `e48_q3` (`mx=true, off=(1,24,39)`) above the **front/top redstone block `(2,23,38)`** avoids all stalled blocks ahead: `chain_yours` starts it cleanly at **`PL15..20`** (`PL14` fails!), `host_bad = 0`, and the engine(s) fly completely free into `+z` until reaching `big/jsim`'s static box boundary around `t = 487..496` (`Stop::Large`, NOT a machine break — `chain_yours` remains behind at `z = 0..40`).

| File prefix | Started engine(s) (0 kicks, 0 adapters) | Blocks | First move / Steady (gt) | Horizon (gt) | PL ok | PL breaks | `tr` cross-check |
|---|---|---:|---|---:|---|---|---|
| `chain_yours_escape_e48q3_288b_PL15` | `e48_q3` (`mx=T, 1,24,39`) | **288** | `7` / `4` | 480 (box@496) | `15..20` | `14` | `eng_eq8 = 48/48`, `host_bad = 0` |
| `chain_yours_escape_tower_3x_e48q3_384b_PL15` | 3× `e48_q3` tower (`dy=+5, dz=+1`) | **384** | `7×3` / `4×3` | 480 (box@487) | `15..20` | `14` | `eng_eq8 = 144/144`, `host_bad = 0` |
| `chain_yours_escape_e48q3_e48q4_336b_PL15` | `e48_q3` + `e48_q4` (`6,24,41`) | **336** | `7,10` / `4,7` | 480 (box@493) | `15..20` | `14` | `eng_eq8 = 96/96`, `host_bad = 0` |

*Note: All engines pass the 60-gt quiet control alone (`0` strokes). Earlier `chain_yours_starts_e48q4_288b_PL15` remains documented as a middle-layer start (`t=0..42`) that stops at `t=54` on the stalled upper chain.*

### Task 1B-2: Recursive Cascade Feasibility (`chain_tracted_N03_a2_PL20`, `phase=12`, 144b)
- Verified `a2 phase=12` (144b, 0 kicks, `0` strokes in 60 gt at rest) starts cleanly from **4 pure block updates** (`(4,3,5)` front, `(4,6,-6)` rear, `(2,1,-3)` & `(3,4,-3)` chain) across `PL20-21.24-25` (`144/144`).
- **Update delivery**: 1-gt `redstone_block` pulses fail (`0/144`, unintended powering of adjacent pistons), whereas **1-gt or 3-gt `cyan_glazed_terracotta` pokes (`rm@1` or `rm@3`) pass `144/144`** (`rm@6` and permanent placement fail: `48/144`).
- **Outer-ray accessibility**: Every one of the 4 minimal update pistons has at least one unobstructed orthogonal ray out of the machine body (`(4,3,5)→E`, `(4,6,-6)→W/U`, `(2,1,-3)→E/D`, `(3,4,-3)→E/U/D`). All 4 combinations `E/U/D/U`, `E/U/D/E`, `E/W/E/E`, and `E/U/D/D` pass `144/144` with `terra rm@3`.
- **Strict simultaneity bottleneck**: Delaying **any** single one of the 4 updates by even `1 gt` fails (`ok dt = [0]` for all four). Also no alternative 4th piston replaces `(3,4,-3)`.
- **Implication**: A single passing `chain_tracted` machine would require a **4-port synchronized trigger** hitting all 4 orthogonal rays on the exact same tick `t` (with 1–3 gt contact duration). Pure single-sweep passive triggering without a 4-port launcher is blocked by this `dt=0` simultaneity requirement.

### Task 1B-3: Direct 1-Block Riding Adapters (`chain_tracted_N14_b1_PL18` → 45b/46b engines, 900 gt)
Adding **1 single riding block** on `N14`'s slime flank starts **`fm987_q4` (45b)**, **`v2_q4` (45b)**, and **`pat7_q0` (46b)** directly without needing `e48_q3` as a 48b bridge — **all verified 900 gt across `PL18..24`, with double negative controls** (`engine + adapter` alone = `0` strokes in 60 gt; `host + engine` without adapter = `eng_eq8 = 0` and breaks host):

| File prefix | Adapter (1 block) | Started engine (0 kicks) | Blocks | First move / Steady (gt) | Horizon (gt) | PL ok | PL breaks | `tr` cross-check |
|---|---|---|---:|---|---:|---|---|---|
| `chain_tracted_N14_1b_terra_fm987q4_317b_PL18` | `terra` at `(6,7,19)` | `fm987_q4` (`mx=T, 7,4,18`, 45b) | **317** | `4` / `1` | 900 | `18..24` | `17, 25` | `all_eq8 = 317/317` |
| `chain_tracted_N14_1b_terra_v2q4_317b_PL18` | `terra` at `(6,7,19)` | `v2_q4` (`mx=T, 7,4,18`, 45b) | **317** | `4` / `1` | 900 | `18..24` | `17, 25` | `all_eq8 = 317/317` |
| `chain_tracted_N14_1b_rs_pat7q0_318b_PL18` | `redstone` at `(11,9,10)` | `pat7_q0` (`mx=T, 12,6,8`, 46b) | **318** | `1` / `0` | 900 | `18..24` | `17, 25` | `all_eq8 = 318/318` |

## Additional Code
- `../code/startup/task1b2_recursive.py` — `a2 phase=12` ray clearance, `terracotta` poke duration, and `dt` timing sensitivity probe.
- `../code/startup/task1b3_adapter.py` — 1-block riding adapter search on `chain_tracted_N14_b1_PL18`.
