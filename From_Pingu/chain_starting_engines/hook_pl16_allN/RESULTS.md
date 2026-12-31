# `hook_pl16_allN`: Closed `engine + N-layer chain + engine` at `PL16` (`N = 1..20`)

> **Simulator only.** All verified machines were checked for **900 gt** in `huge/target/release/tr` (compiled against `big/jsim`). Nothing was tested in-game.

## Summary

We completed the **`N ≡ 4 (mod 5)`** family on `e48 + f178` across **`N = 4, 9, 14, 19`** — unlocking **both** the opposite-parity lengths **`N = 4` (154b, new smallest `PL16` closed machine!)** and **`N = 14` (294b)** using honey↔slime-swapped rear engines (`fm987_sw`, `v2_sw`). All four verify **`PL16–28`** for **900 gt** (breaking at `15` and `29`).

We also exhaustively scanned the remaining half of `EXTRA=2` (`13,809..27,618`, yielding **1,319 new `PL16` bodies / 429 families** in `hook/pl16_e2b.txt`) and ran focused `ONLY_R` / `EXACT_N` rear searches on `f178` across all 5 `N mod 5` residues, all 8 rear engines + mirrors + phase shifts `q=0..4` (with verified standalone kick orders!) + honey↔slime swaps `_sw`, up to `ADD=4 EVO=40 EVO_CAP=8`. **No closures were found at `PL16` for `N ≡ 0, 1, 2, 3 (mod 5)`.**

## Full `N = 1..20` Table (`PL16`)

| N | `N mod 5` | Status | Best saved prefix (`hook_pl16_allN/`) | Rear engine | Blocks | Verified PL (900 gt) | Breaks (tested `15..32`) |
|---:|---:|---|---|---|---:|---|---|
| 1 | 1 | Not found | — | — | — | — | — |
| 2 | 2 | Not found | — | — | — | — | — |
| 3 | 3 | Not found | — | — | — | — | — |
| **4** | **4** | **PASS** | `pl16-28_e48_f178_fm987sw_L4_b154` | `fm987_sw` | **154** | **`PL16–28`** | `15` (bad=154), `29` (616), `30..32` (610) |
| 5 | 0 | Not found | — | — | — | — | — |
| 6 | 1 | Not found | — | — | — | — | — |
| 7 | 2 | Not found | — | — | — | — | — |
| 8 | 3 | Not found | — | — | — | — | — |
| **9** | **4** | **PASS** | `pl16-28_e48_f178_v2_L9_b224` (`fm987` too) | `v2`, `fm987` | **224** | **`PL16–28`** | `15`, `29` |
| 10 | 0 | Not found | — | — | — | — | — |
| 11 | 1 | Not found | — | — | — | — | — |
| 12 | 2 | Not found | — | — | — | — | — |
| 13 | 3 | Not found | — | — | — | — | — |
| **14** | **4** | **PASS** | `pl16-28_e48_f178_fm987sw_L14_b294` (`v2_sw` too) | `fm987_sw`, `v2_sw` | **294** | **`PL16–28`** | `15` (bad=294), `29..30` (550), `31..32` (535) |
| 15 | 0 | Not found | — | — | — | — | — |
| 16 | 1 | Not found | — | — | — | — | — |
| 17 | 2 | Not found | — | — | — | — | — |
| 18 | 3 | Not found | — | — | — | — | — |
| **19** | **4** | **PASS** | `pl16-28_e48_f178_v2_L19_b364` | `v2` | **364** | **`PL16–28`** | `15`, `29` |
| 20 | 0 | Not found | — | — | — | — | — |

*Note: `N = 4` (`154b`, `10` kicks) is obtained directly from `N = 14` (`fm987_sw`, `294b`) by cutting 10 chain layers (`d10 = (+20, +10, +18)`) and dropping `chain 5 item 300` (matching `drop=1`). Because `f178` flips parity every 5 layers (`d5 = (-10, -5, -9)`), `N = 4, 14, 24, ...` use `fm987_sw` / `v2_sw`, while `N = 9, 19, 29, ...` use `v2` / `fm987`.*

## Exhaustive Search Summary (What Passed vs What Did Not)

All runs executed on cores `0-5` (`taskset -c 0-5`) inside `From_Pingu/chain_starting_engines/code/hook_pl16_allN/`.

| Run | Target | Config | Scope | Best result (`LIMIT=16`) |
|---|---|---|---|---|
| `all8_a2` | `hf176_16/h0` (`f178`), `N=2..16` | `ADD=2 LEAST=2 MORE=2 EVO=25` | 8 base engines, 1,800 jobs | **21 × `t=120`** (`N=9`, `fm987`/`v2` `rest 0`) |
| `sw_a3` | `hf176_16/h0` (`f178`), `N=2..16` | `ADD=3 LEAST=2 MORE=2 EVO=40` | 8 `_sw` engines | **9 × `t=120`** (`N=14`, `fm987_sw`/`v2_sw` `rest 0` → also yielded **`N=4`**) |
| `q1..q3` fix | `e48, fm987, pat7, v2` × `q=1..3` | Exact permutation search | All 12 phase-shifted pairs | All 12 fixed & verified standalone at `PL16` |
| `ex_n10..n13` | `f178`, `N=10, 11, 12, 13` | `ONLY_R`, `EXACT_N`, `ADD=3 EVO=30` | `q0/q1/q2/q3` + `_sw` | Best `t=9` (`n10`, `n13`), `t=3` (`n11`), `0` seeds (`n12` due to `(first,drop)` pairing) |
| `n5_10_r1`..`n8_13_r4` | `f178`, `N=5..13` | Fixed `(first,drop)`, `ONLY_R`, `ADD=3 EVO=40 EVO_CAP=8 TRIES=16` | 600–650 jobs each | Best: `r=1` `t=6`, `r=2` `t=3`, `r=3` `t=12` (`e48`), `r=4` `t=9` (`v2m`/`fm987m`) |
| `n7_12_a4`, `n8_13_a4` | `f178`, `N=7,12` & `N=8,13` | `ONLY_R`, `ADD=4 EVO=40 EVO_CAP=8 TRIES=16` | 400 jobs each | Best: `r=3` `t=12`, `r=4` `t=9` |
| `e2a_all` | `pl16_e2a.txt` (1,472 bodies) | `ADD=2 PER=1 EVO=25` | `e48,e48m,fm987m,v2m,pat7,pat7m` (70,452/144,450 jobs) | 0 × `t=48` (best `t=12`) |
| `scan_e2b` | `EXTRA=2` half 2 (`13,809..27,618`) | `LIMIT=16 EXTRA=2 TRIES=24` | 1,279,215 cands / 4,101,014 runs (218s) | **1,319 new `PL16` bodies (429 families)** → `hook/pl16_e2b.txt` |
| `r16_e2b_a2` | `pl16_e2b.txt` (429 families) | `ADD=2 PER=2 EVO=40` | `fm987,v2` (67,950/67,950 jobs) | 0 × `t=48` (best `t=12`) |
| `r16_e2b_ep` | `pl16_e2b.txt` (429 families) | `ADD=2 PER=1 EVO=30` | `e48,e48m,pat7,pat7m` (87,502/91,200 jobs) | 0 × `t=48` (best `t=12`) |

### Note on Failure Mode of `f178` at `r ≠ 0`
Diagnosing `n7_12_r3/r0` (`e48 rest 3`, `N=12`) showed the rear engine runs through `t=0,3,6,9` before multiple `rear` pistons (`258, 259, 263, 264`) stall with `len=0` (push limit exceeded) at `t=9..12`. Also, testing `n7_12_r3/r0`, `n8_13_r4/r0`, and `n5_10_r1/r0` up to `PL24` did not fix the stall, confirming it is a structural rear-interface mismatch for `f178` at `r ≠ 0` under `ADD <= 4`.

## Saved Files (`From_Pingu/chain_starting_engines/hook_pl16_allN/`)
- `pl16-28_e48_f178_fm987sw_L4_b154.{txt,kicks,layers}` (`N=4`, **154b**, `PL16–28`, 900 gt)
- `pl16-28_e48_f178_v2_L9_b224.{txt,kicks,layers}` (`N=9`, **224b**, `PL16–28`, 900 gt)
- `pl16-28_e48_f178_fm987_L9_b224.{txt,kicks,layers}` (`N=9`, **224b**, `PL16–28`, 900 gt)
- `pl16-28_e48_f178_fm987sw_L14_b294.{txt,kicks,layers}` (`N=14`, **294b**, `PL16–28`, 900 gt)
- `pl16-28_e48_f178_v2sw_L14_b294.{txt,kicks,layers}` (`N=14`, **294b**, `PL16–28`, 900 gt)
- `pl16-28_e48_f178_v2_L19_b364.{txt,kicks,layers}` (`N=19`, **364b**, `PL16–28`, 900 gt)

## Code & Artifacts (`From_Pingu/chain_starting_engines/code/hook_pl16_allN/`)
- `gen_rear_phases.py` — generates `eng_*_q0..q4.txt` and `_sw` variants (all 12 `q1..q3` kick orders fixed & verified).
- `sjs/src/bin/rear_n.rs` — `rear` with `ONLY_R`, `EXACT_N`, `EVO_CAP`, `TRIES`, and `UNTIL`.
- `sjs/src/bin/pure_pl16_r.rs` — `pure_pl16` with `ONLY_R`.
- `hook/pl16_e2b.txt` — 1,319 newly scanned `PL16` bodies (429 families) from `EXTRA=2` half 2.
