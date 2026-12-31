# Showcase Litematics (4 in 15 = 5.333 b/s)

All 35 Version 7 `.litematic` files below were round-trip verified directly from the `.litematic` file in the simulator (`big/jsim` / `fly`). Nothing tested in-game.

Matching coordinate-aligned `.kicks` files sit next to each multi-block chain schematic for simulator replay; items `01`–`05` start from a single block update.

| File | Blocks | PL | Start | What it shows |
|---|---:|---|---|---|
| `01_engine_PL15_under_start.litematic` | 48 | `PL15+` | update (3,0,1) | PL15 engine (48b), starts from 1 block update underneath. |
| `02_engine_PL15_side_start.litematic` | 48 | `PL15+` | update (0,1,2) | PL15 engine (48b), starts from 1 block update on side. |
| `03_engine_PL16_45b_side_start.litematic` | 45 | `PL16+` | update (4,3,2) | Lightest PL16 engine (45b), starts from 1 block update on side. |
| `04_engine_PL16_side_top_start.litematic` | 46 | `PL16+` | update (4,3,2) | PL16 engine (46b), starts from 1 block update on side or top. |
| `05_engine_PL16_front_start.litematic` | 46 | `PL16+` | update (2,2,4) | PL16 engine (46b), starts from 1 block update on front face. |
| `06_closed_N04_PL16-28_154b.litematic` | 154 | `PL16-28` | .kicks | Smallest PL16-28 closed engine + 4L chain + engine (154b). |
| `07_closed_N09_PL16-28_224b.litematic` | 224 | `PL16-28` | .kicks | Closed engine + 9L chain + engine at PL16-28 (224b). |
| `08_closed_N14_PL16-28_294b.litematic` | 294 | `PL16-28` | .kicks | Closed engine + 14L chain + engine at PL16-28 (294b). |
| `09_closed_N19_PL16-28_364b.litematic` | 364 | `PL16-28` | .kicks | Closed engine + 19L chain + engine at PL16-28 (364b). |
| `10_closed_N19_starts_PL15_engine_PL16-28.litematic` | 412 | `PL16-28` | .kicks (host only) | Closed PL16-28 machine starting a resting PL15 engine from its middle chain (0 adapters, 0 engine kicks). |
| `11_closed_N10_PL17#_239b.litematic` | 239 | `PL17#` | .kicks | Zero-transient closed engine + 10L chain + engine at PL17# (239b). |
| `12_closed_N12_PL17-28_271b.litematic` | 271 | `PL17-28` | .kicks | Closed engine + 12L chain + engine at PL17-28 (271b). |
| `13_closed_N22_starts_PL15_engine_PL17-26.litematic` | 459 | `PL17-26` | .kicks (host only) | Closed PL17-26 machine starting a resting PL15 engine from its middle chain (0 adapters, 0 engine kicks). |
| `14_front_hook_PL15-28_364b.litematic` | 364 | `PL15-28` | .kicks | PL15 engine pulling a 24L 3+1 chain at PL15-28. |
| `15_closed_starts_1_engine_PL18-24_259b.litematic` | 259 | `PL18-24` | .kicks (host only) | Smallest PL18-24 closed machine starting 1 resting PL15 engine (259b). |
| `16_closed_sweep40_starts_engine_PL18-24.litematic` | 319 | `PL18-24` | .kicks (host only) | Resting PL15 engine placed 40 blocks ahead; triggered cleanly when passing machine arrives at t=151. |
| `17_closed_starts_3_engines_cascade_PL18-24.litematic` | 475 | `PL18-24` | .kicks (host only) | Sequential 3-engine cascade started along the middle chain at t=7, 22, 37. |
| `18_closed_starts_5_engine_tower_PL18-24.litematic` | 511 | `PL18-24` | .kicks (host only) | 5-high vertical engine-to-engine tower started from a passing chain below (511b). |
| `19_closed_cross_family_cascade_PL18-24.litematic` | 364 | `PL18-24` | .kicks (host only) | Chain starts a PL15 engine which in turn starts a 45b PL16 engine with 0 adapters. |
| `20_closed_1b_terra_adapter_45b_engine_PL18-24.litematic` | 317 | `PL18-24` | .kicks (host only) | 1 terracotta riding block directly starts a side-mounted 45b PL16 engine. |
| `21_closed_1b_rs_adapter_46b_engine_PL18-24.litematic` | 318 | `PL18-24` | .kicks (host only) | 1 redstone riding block directly starts a side-mounted 46b PL16 engine. |
| `22_open_chain_launches_PL15_engine_PL15-20.litematic` | 288 | `PL15-20` | .kicks (chain only) | Open diagonal 3+1 chain launches a resting PL15 engine into free flight. |
| `23_open_chain_launches_3_engine_tower_PL15-20.litematic` | 384 | `PL15-20` | .kicks (chain only) | Open diagonal 3+1 chain launches a 3-high vertical tower of PL15 engines into free flight. |
| `24_pulled_chain_starts_engine_PL16-25.litematic` | 387 | `PL16-25` | .kicks (host only) | Engine-pulled 24L chain starts a resting PL15 engine purely from chain layer 5. |
| `25_adapted_flat_2plus2_chain_PL14-40.litematic` | 325 | `PL14-40` | .kicks | Flat 2+2 chain widened with +1 block/layer (13 b/l, 25L). |
| `26_adapted_diag_down_2plus2_chain_PL14-38.litematic` | 325 | `PL14-38` | .kicks | Diagonal-down 2+2 chain widened with +1 block/layer (13 b/l, 25L). |
| `27_adapted_flat_3plus1_chain_PL14-18.litematic` | 325 | `PL14-18` | .kicks | Flat 3+1 chain widened with +1 block/layer (13 b/l, 25L). |
| `28_adapted_diag_up_2plus2_chain_PL15#.litematic` | 375 | `PL15#` | .kicks | Diagonal-up 2+2 chain adapted via ballast (15 b/l, 25L). |
| `29_flat_2plus2_starts_PL15_engine_PL15-40.litematic` | 1088 | `PL15-40` | .kicks (chain only) | Adapted flat 2+2 chain starting a resting PL15 engine with 0 adapters. |
| `30_diag_2plus2_starts_PL15_engine_PL15-38.litematic` | 1088 | `PL15-38` | .kicks (chain only) | Adapted diagonal-down 2+2 chain starting a resting PL15 engine (zero shared strokes). |
| `31_diag_2plus2_starts_PL16_engine_PL16-38.litematic` | 1086 | `PL16-38` | .kicks (chain only) | Adapted diagonal-down 2+2 chain starting a resting PL16 engine (zero shared strokes). |
| `32_diag_up_2plus2_starts_PL15_engine_PL15#.litematic` | 1248 | `PL15#` | .kicks (chain only) | Adapted diagonal-up 2+2 chain starting a resting PL15 engine (zero shared strokes). |
| `33_flat_2plus2_rear_hook_PL16-26+.litematic` | 281 | `PL16-26+` | .kicks | PL16 rear engine hooking a flat 2+2 chain with 0 added engine blocks. |
| `34_closed_flat_2plus2_N10_PL22-38_216b.litematic` | 216 | `PL22-38` | .kicks | First closed flat 2+2 engine + 10L chain + engine (216b). |
| `35_closed_diag_2plus2_N10_PL22-27_216b.litematic` | 216 | `PL22-27` | .kicks | First closed diagonal-down 2+2 engine + 10L chain + engine (216b). |
