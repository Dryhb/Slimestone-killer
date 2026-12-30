# Block Building Improvement Plan — Path to `> 5.000 b/s` at Vanilla push limit 12

*Saved 2026-12-28. Workspace: `/home/dryhb/Documents/MC/AI/Slimestone-killer`. Always prefix Cargo commands with `. ./env.sh &&`. External folders (`../BedrockSimu/`, `../Lean-MineCraft-Model/`, `../fmdb/`) are READ ONLY.*

---

## 1. Current State & Verified Baselines

All tests pass (`jsim` 14/14, `slimestone-tools` 17/17). Website runs at `http://localhost:8765/` (`web/data.js`: 189 machines) with an interactive Push Limit vs Speed Pareto frontier (`Pareto` / `P`) and multi-version `.litematic` export (MC 1.12.2 v4 through MC 26.3 v7).

| Speed | Best Verified Build | Push Limit | Loads | Blocks / Pistons / Updaters | File |
|---|---|---|---|---|---|
| **5.000 b/s** (`3 in 12`) | Lighter than catalog `FM-987` (40 blk) | **PL12** | `[10, 12, 11, 9]` | 34 blk, 12 pist, 0 up | `search/suite/3in12_pl12.layout` |
| **5.333 b/s** (`4 in 15`) | `FM-987` topology generalized to `m=4` | **PL16** | `[13, 16, 16, 12]` | 45 blk, 16 pist, 0 up | `search/suite/fm987_4in15_4in15_pl16.layout` |
| **5.333 b/s** (`4 in 15`) | `seg 0` steals `p8` (`t=12`), `seg 1 -> 14` | **PL16** | `[15, 14, 16, 13]` | 46 blk, 16 pist, 0 up | `search/suite/4in15_pat7.layout` |
| **5.556 b/s** (`5 in 18`) | `FM-987` topology generalized to `m=5` | **PL20** | `[18, 20, 19, 15]` | 56 blk, 20 pist, 0 up | `search/suite/5in18_pl20.layout` |

*(Catalog world record in `fmdb` for horizontal push limit 12 is 5.000 b/s: `FM-987`, `FM-2019`, `FM-1754`, `FM-1753`.)*

---

## 2. Exact Diagnosis: Why `> 5.000 b/s` Currently Plateaus at push limit 16

### A. The `MOVE = 3` Piston-Count Conservation Law (Standard Model)
In Java 26.3 (`jsim/tests/timing.rs`), every normal move and every 0-tick shot takes `3 gt` before the block/piston can act again (`MOVE = 3`, `BUSY + ZERO = 3`).
- Any $k$-shot piston making $m$ moves in cycle $c$ satisfies $3(m + k) \le c$.
- To beat `5.000 b/s` ($c < 4m$), we must have $3k < m$, so without shoves or instant teleportation:
  $$\text{incoming pistons per segment} \ge \left\lceil \frac{m}{k} \right\rceil \ge \mathbf{4}$$
  (This holds for ALL speeds `> 5 b/s`: `4 in 15`, `7 in 27`, `10 in 39`, etc.)
- In `fm987_4in15_4in15_pl16.layout` (`[13, 16, 16, 12]`), the per-segment breakdown is:
  - `seg 0`: `5 glue + 1 RS + 7 riders = 13`
  - `seg 1`: `6 glue + 3 RS + 7 riders = 16`
  - `seg 2`: `6 glue + 4 RS + 6 riders = 16`
  - `seg 3`: `4 glue + 0 RS + 8 riders = 12`
  - Sum = `57` across 4 segments (average `14.25`). Reaching push limit 12 requires shaving **9 total load units** (`<= 48` total, `<= 12` max).

### B. Concrete Builder Bottlenecks Found in `tools/src/construct/build/`
1. **Greedy per-piston Redstone placement (`place.rs::options`)**:
   - Placing a 1-piston-only QC Redstone block at `dx = +1, above = true` on top of existing glue costs `c = 1` (0 new glue), while placing a **sharable** `dx = 0, side = true` Redstone block (which can power up to 4–6 pistons simultaneously, already proven working in `3in12_pl12.layout`) costs `c = 2` (1 RS + 1 glue) for the first piston.
   - `squeeze.rs::replace()` moves 1–6 random pistons without specifically targeting all pistons sharing a segment's power, creating a multi-piston energy barrier that leaves `seg 1` with 3 RS and `seg 2` with 4 RS instead of 1–2 shared RS blocks.
2. **Unused `plate = 1` shared-Redstone T-shape**:
   - Hand analysis showed `4 in 15` can arithmetically reach `[12, 12, 12, 12]` (36 blocks) if the exact-sync pushers (`1<-3` at `t=0` and `2<-0` at `t=12`) use `plate = 1` pushing a Redstone block (`-1` rider + `-1` glue on victim) while the other 3 pushers wrap around that exact Redstone block in a T-shape (`dx = 0, side = true`).
   - Currently `around.rs::cheapest()` prices `plate = 1` as `+1` extra block with zero credit for shared power or reduced victim riders, so it is almost never chosen jointly with the other 3 pushers.
3. **0-tick annealing & team survival (`search.rs::work`, `price.rs::energy`, `place.rs::insert_near`)**:
   - In `search.rs::work()`, teams are ranked between rounds solely by `energy`, NOT `rank != [usize::MAX]` (whether they actually fly). Low-load broken states with `uncovered_zeros > 0` frequently overwrite heavier flying states, causing 70–100% of seeds to return `None` on new zero-spike bipartite graphs (`bip4_0213`, `bip4_0314`).
   - Raising `uncovered_zeros` penalty too high (`1.8^k`) breaks annealing because `heat <= 0.5` (`most <= 1.5 * energy`), blocking 1-step bridge moves.
   - `place.rs::cheapest()` does NOT score whether a candidate piston placement gets a same-tick neighbor update (`zero_updated`); only the final `energy()` sees `uncovered_zeros`.
4. **Missing Java mechanic in the model (`physics.rs` / `behaviours.rs`) — 0-tick sticky-piston instant teleportation**:
   - **Verified directly in `jsim` (Java 26.3)**: a sticky piston `P_back` receiving a 0-tick pulse at tick `t = 0` extends, retracts, and calls `finalTick()` on the front piston `P_front` directly in front of it, teleporting `P_front` `+1` block solidly in tick `0`. `P_front` then extends to push a full slime segment AND 0-tick retracts **all inside tick `t = 0`** (ready again at `t = 3`).
   - This breaks the `ceil(m/k) >= 4` limit on `P_front`: in `4 in 15`, ONE `{P_back, P_front}` pair fires at **both** `t = 9` (teleported) and `t = 0` (normal), with **`0` riders on its victim segment** (gap = 1 air block on all moving ticks!), saving `-2` glue, `-1` RS, and `-2` riders on `seg 1` and `seg 2` (`16 -> 11–12`).

---

## 3. Detailed Implementation Plan (Ordered by Priority)

### Phase 1: Fix 0-Tick Builder Reliability & Placement Scoring (`tools/src/construct/build/`) — **DONE (2026-12-28)**
**Findings & Kept Changes:**
1. **Kept — Preserve flying teams across rounds (`tools/src/construct/build/search.rs`)**: `work()` now keeps up to `half` surviving flying teams (`rank != [usize::MAX]`) when any exist, filling remaining slots with the lowest-energy non-flying teams.
2. **Kept — Multi-piston-aware `attach_updaters()` (`tools/src/construct/build/place.rs`)**: evaluates single moving-block updaters across all uncovered 0-tick pistons simultaneously, picking highest coverage then lowest `loads[s]` before falling back to sideways pistons.
3. **Reverted after benchmark**: `1.28^weights.2` energy penalty, `weights.2 > 3` reject in `real()`, and `tries.max(8)` froze `fm987_4in15` at `0/6` (10.5s/seed); keeping linear `1.0 + 0.35 * weights.2` with `tries = 4` improved `fm987_4in15` (words `w0, w0, w2, w3`) from `PL19` (`[17,19,14,16]`, 1 updater) in control to **`PL16` (`[13,16,16,12]`, 0 updaters)** in 8.3s/seed (`1/6` flying at 100k steps). `bip4_0213` / `bip4_0314` still get `0/6` (loads ~21–28 with 1–2 uncovered 0-tick pistons).
4. **Verified**: `graphs` 5/5 passing (including `FM-987` PL12), 0 compiler warnings in `slimestone-tools`.

---

### Phase 2: Shared-Redstone & `plate = 1` Multi-Piston Squeezer (`tools/src/construct/build/squeeze.rs` & `place.rs`) — **DONE (2026-12-28)**
**Implemented:**
- Added 4th squeezer `"repower"` (`weight = 6`, `"replace"` trimmed `49 -> 43`) in `tools/src/construct/build/squeeze.rs`: finds the segment carrying the most (`>= 2`) Redstone blocks, removes all pistons powered by those Redstone blocks together so old scattered sources prune away, and re-inserts them jointly.
- **Benchmark (`fm987_4in15`, 140k steps + 15s `explore`)**: still plateaus at **`push limit 16`** (`[13, 16, 16, 12]` / `[15, 14, 16, 13]`, `rs = 8`, `actual_limit = Some(16)`), confirming the `MOVE = 3` standard-model ceiling on `fm987_4in15`.
- *Remaining optional idea from Phase 2*: explicit `plate = 1` victim-rider credit in `around.rs` and same-word offload squeezer.

---

### Phase 3: Direct `jsim` Push-Limit Evaluation (`tools/src/construct/build/search.rs` & `export.rs`) — **DONE (2026-12-28)**
**Implemented:**
- Added `Layout::actual_limit(&self) -> Option<usize>` in `tools/src/construct/export.rs` (walks down from `self.limit()` verifying `self.flies(best - 1, 2, 16)` in `jsim`).
- Wired `actual_limit()` into `tools/src/construct/build/search.rs::real()` for 0-tick layouts with `12 < limit <= 16`, so any machine whose real Java push limit is below worst-case `loads()` is ranked by its actual limit immediately.
- Confirmed `fm987_4in15_4in15_pl16.layout` has `actual_limit = Some(16)`.

---

### Phase 4: 0-Tick Sticky-Piston Instant Teleportation (`{P_back, P_front}` 2-Shot Pushers) — **`jsim` PROOF DONE (2026-12-28)**
**Verified end-to-end in `jsim` (Java 26.3):**
- `t=9`: `P_back` (`sticky`, EAST at `[1,0,0]`) 0-tick teleports `P_front` (`[2,0,0] -> [3,0,0]`), `P_front` pushes `seg 1` (`4->5`), updater (`[3,1,0]`) 0-tick retracts `P_front` (6 piston block-events all inside tick 9!).
- `t=12`: `seg 2` carries `P_front` (`3->4`, `2` blocks moved — confirming `P_front` is solid & movable 3 gt later).
- `t=15 (=0)`: `P_front` at `[4,0,0]` automatically fires **Shot #2**, pushing `seg 1` (`5->6`).
- **Next step**: integrate tandem `{P_back, P_front}` teleport role into `physics.rs` / `behaviours.rs` / `column.rs` / `build/place.rs` (or hand-assemble a full 4-segment `4 in 15` machine in `jsim` using this verified unit to hit **push limit 12**).

#### Verified `4 in 15` Surgical Findings (2026-12-28)
- Exact per-tick breakdown of `fm987_4in15_4in15_pl16.layout` (`loads = [13, 16, 16, 12]`, sum `57`):
  - `seg 0 (honey)`: `own = 6 (5 glue, 1 RS)` + peak `7` riders (`t=6, 9`) = `13`
  - `seg 1 (slime)`: `own = 9 (6 glue, 3 RS)` + peak `7` riders (`t=0`) = `16` *(even with 0 RS, `6 glue + 7 riders = 13 > 12`)*
  - `seg 2 (slime)`: `own = 10 (6 glue, 4 RS)` + peak `6` riders (`t=12`) = `16`
  - `seg 3 (slime)`: `own = 4 (4 glue, 0 RS)` + peak `8` riders (`t=12`) = `12`
- Exact per-tick breakdown of `4in15_pat7.layout` (`loads = [15, 14, 16, 13]`, sum `58`): `seg 1` dropped `16 -> 14` by offloading `p8` to `seg 0`.
- Shared-RS surgery confirmed `seg 2` swaps (`loads = [12, 16, 14, 12]`) leave `p11/p13` unpowered because each `RS(1)`/`RS(2)` already powers 2–3 pistons (`(pusher, puller)` mutual-update pairs).
- Verified `seg 2`-driven `{P_back1, P_front1}` unit in `jsim`: `P_back1` moves on `seg 2`'s exact word (`0,3,6,12`, rests `9`); `t=9` teleports `P_front1` + fires Shot #1 + 0t retracts; `t=12` carries both; `t=15 (=0)` fires Shot #2 automatically.
**Goal:** If standard `MOVE = 3` block-building cannot break below push limit 13 to 14 on `4 in 15`, exploit the Java 26.3 instant-teleportation mechanic already verified in `jsim`.

#### Verified `jsim` Tick-0 Cascade (Already Tested & Passing)
- `P_back` (`sticky`, EAST) at `[0,0,0]` + `P_front` (`pusher`, EAST) at `[1,0,0]` + Victim Slime at `[3,0,0]` + Victim Redstone at `[2,1,1]` + Updater at `[2,1,0]`:
  1. `t=0`: `P_back` extends -> pushes `P_front` to `[2,0,0]` (B36)
  2. `t=0`: `P_back` power cut -> `P_back` retracts -> **`finalTick()` teleports `P_front` solidly to `[2,0,0]` in tick 0**
  3. `t=0`: `P_front` extends at `[2,0,0]` -> pushes 4-block slime segment (including `[2,1,1]` Redstone)
  4. `t=0`: Updater extends -> updates `P_front` -> **`P_front` retracts in tick 0**
  5. `t=2` BE phase: both `P_front` and Victim are solid -> **ready again at `t=3`!**

#### Exact 15-gt Choreography (`4 in 15 = 5.333 b/s`)
For victim `seg 1` (`0, 3, 6, 9`, rests `12`):
- `P_front1` (at `x=0` at `t=0`, fires **twice**: `t=0` and `t=9`):
  - `t=0`: fires Shot #2 (`seg 1: 1->2`), `P_back1` moves `-2 -> -1`
  - `t=3`: `P_back1` (`-1->0`) shoves `P_front1` (`0->1`) from behind (no glue on `P_front1`!)
  - `t=6`: `P_back1` (`0->1`) shoves `P_front1` (`1->2`) from behind (no glue on `P_front1`!)
  - `t=9`: `P_front1` at `2` touches NO glue -> `P_back1` (`1`) **0-tick teleports `P_front1` (`2->3`)**, `P_front1` fires Shot #1 (`seg 1: 4->5`)!
  - `t=12`: `Glue(2)` (which rested at `t=9` at `x=3`, 1 block ahead during `t=3,6,9`!) carries `P_front1` (`3->4`); `seg 1` rests at `5`.
  - `t=15 (=0)`: `P_back1=2, P_front1=4, seg 1=5` — exact `+4` period!
  - **Same `Redstone(1)` at `dx=+1, dy=+1` powers BOTH `t=0` and `t=9` shots (`diff=+2` at all other ticks)!**
  - **Victim `seg 1` carries `P_front1` `0` times (`gap=2` on all moving ticks)!**

#### Implementation Steps for Phase 4
1. **Direct `jsim` prototype first (fastest validation)**:
   - Write a standalone Rust test in `tools/tests/` that starts from `search/suite/fm987_4in15_4in15_pl16.layout`, surgically replaces `(p0, p2)` on `seg 1` with `{P_back1, P_front1}` and `(p9, p10)` on `seg 2` with `{P_back2, P_front2}`, and verifies `jsim::fate(&mut sim, &machine, 12, 300, 3)`!
   - If it flies at push limit 12, run `import::layout(&machine, 12)` (or save directly to `flyers/` + `web/data.js`).
2. **Integrate into solver (`tools/src/construct/`)**:
   - Add `Teleport` carrier / tandem sticky-pusher role to `physics.rs` (`MOVE = 0` on the specific tick a piston is 0-tick sticky-pushed from behind while touching no glue) and `behaviours.rs::Job::volleys()` (allowing 2-shot volleys in `c = 15` when one move is teleported).
   - Add tandem `{P_back, P_front}` placement in `column.rs` and `build/place.rs`.

---

## 4. Quick Commands to Resume Later

```bash
# 1. Load local Rust toolchain
. ./env.sh

# 2. Verify clean baseline tests
cargo test --release --manifest-path jsim/Cargo.toml --target-dir target
cargo test --release --manifest-path tools/Cargo.toml --target-dir target

# 3. Rebuild site data after any new layout in flyers/ or search/suite/
cargo build --release --manifest-path tools/Cargo.toml --target-dir target --bin site
target/release/site

# 4. Run local website (Pareto plot + multi-version .litematic export)
python3 -m http.server 8765 --directory web
```

---

## 5. New angle (2026-12-28): rings
The words `4,4,3,0` of all 4 in 15 builds force 7 riders on a segment; a ring of 5 segments has 4. See [docs/RING.md](./docs/RING.md): timings are in `search/ring/`, start with 2 in 9.
