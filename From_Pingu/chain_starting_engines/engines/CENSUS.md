# 4-in-15 (5.333 b/s) Engine Startup Census

All engines normalized to `+z` flight with min corner `(0,0,0)` in this directory.
Simulator-only (`big/jsim`, Minecraft Java 26.3 model); nothing tested in-game.

## Key Finding

**Every 4-in-15 engine family — including PL15 `e48` — has at least one quiet rest pose (0 kicks, 0 strokes for 60 gt) that starts from a single block update (`update` on one piston, or a temporary neighbor block removed 1–6 gt later, or in several cases a permanent neighbor block).**

All engines tested under the 8-element D4 symmetry group around the `+z` flight axis (4 rotations × `{identity, mirror-X}`).
**Only `rot=0, mirror_x=false` (identity) and `rot=0, mirror_x=true` (mirror-X) fly.** None of the 90°/180°/270° rotations around Z fly because quasi-connectivity depends on `+y`.

## Summary Table

| File | Blocks | Min PL | Kicks | Quiet at rest (60 gt)? | 1-update starts? | Example 1-update trigger(s) | D4 ok | PL ok (kicked, 15..32 / 16..32) |
|---|---:|---:|---:|---|---|---|---|---|
| `e48_q0` | 48 | 15 | 3 | yes | 0 | — | `(0,F),(0,T)` | `15..32` |
| `e48_q1` | 48 | 15 | 4 | yes | 0 | — | none (`kicks` fail) | — |
| `e48_q2` | 48 | 15 | 4 | yes | 0 | — | none (`kicks` fail) | — |
| `e48_q3` | 48 | **15** | 3 | yes | **14** | `update 3 0 1` (steady@46), `pulse 2 0 1` (steady@45), `temp_poke 2 0 1 terra rm@1/3/6`, `temp_poke 2 0 1 redstone rm@1` | `(0,F)` tested | — (starts by 1u) |
| `e48_q4` | 48 | **15** | 2 | yes | **7** | `update 0 1 2` (steady@46), `temp_poke -1 1 2 terra rm@1/3/6`, `temp_poke 0 2 2 terra rm@1/3` | `(0,F),(0,T)` | `15..32` |
| `e48_bundle` | 48 | **15** | 0 | yes | **7** | `update 4 1 2` (steady@46), `temp_poke 4 2 2 terra rm@1/3/6`, `temp_poke 5 1 2 terra rm@1/3` (mirror of `e48_q4`) | `(0,F),(0,T)` | — (starts by 1u) |
| `e48m_q0` | 48 | 15 | 0 | yes | 0 | — | none | — |
| `pingu987` | 48 | 16 | 0 | yes | **6** | `update 5 2 2` (steady@46), `poke 6 2 2 glass/slime [+1b]`, `temp_poke 6 2 2 terra rm@1/3/6` | `(0,F),(0,T)` | — (starts by 1u) |
| `pingu46` | 46 | 16 | 0 | yes | **6** | `update 4 2 2` (steady@46), `poke 5 2 2 glass/slime [+1b]`, `temp_poke 5 2 2 terra rm@1/3/6` | `(0,F),(0,T)` | — (starts by 1u) |
| `fm987_q0` | 45 | 16 | 3 | yes | 0 | — | `(0,F),(0,T)` | `16..32` |
| `fm987_q1` | 45 | 16 | 4 | yes | 0 | — | none (`kicks` fail) | — |
| `fm987_q2` | 45 | 16 | 4 | yes | 0 | — | none (`kicks` fail) | — |
| `fm987_q3` | 45 | 16 | 3 | yes | 0 | — | none (`kicks` fail) | — |
| `fm987_q4` | 45 | 16 | 2 | yes | **6** | `update 4 3 2` (steady@46), `poke 5 3 2 glass/slime [+1b]`, `temp_poke 5 3 2 terra rm@1/3/6` | `(0,F),(0,T)` | `16..32` |
| `fm987m_q0` | 45 | 16 | 0 | yes | 0 | — | none | — |
| `fm987_os46` | 46 | 16 | 0 | yes | **6** | `update 0 3 2` (steady@46), `poke -1 3 2 glass/slime [+1b]`, `temp_poke -1 3 2 terra rm@1/3/6` | `(0,F),(0,T)` | — (starts by 1u) |
| `v2_q0` | 45 | 16 | 3 | yes | 0 | — | `(0,F),(0,T)` | `16..32` |
| `v2_q1` | 45 | 16 | 4 | yes | 0 | — | none (`kicks` fail) | — |
| `v2_q2` | 45 | 16 | 4 | yes | 0 | — | none (`kicks` fail) | — |
| `v2_q3` | 45 | 16 | 3 | yes | 0 | — | none (`kicks` fail) | — |
| `v2_q4` | 45 | 16 | 2 | yes | **6** | `update 4 3 2` (steady@46), `poke 5 3 2 glass/slime [+1b]`, `temp_poke 5 3 2 terra rm@1/3/6` | `(0,F),(0,T)` | `16..32` |
| `v2m_q0` | 45 | 16 | 0 | yes | 0 | — | none | — |
| `pat7_q0` | 46 | 16 | 2 | yes | **9** | `update 4 3 2` (steady@46), `poke 4 4 2 terra/glass/honey [+1b]`, `poke 5 3 2 glass/slime [+1b]` | `(0,F),(0,T)` | `16..32` |
| `pat7_q1` | 46 | 16 | 3 | yes | 0 | — | `(0,F),(0,T)` | `16..32` |
| `pat7_q2` | 46 | 16 | 4 | yes | **16** | `update 2 2 4`, `update 3 2 4` (steady@46), `temp_poke 2 2 5 terra rm@1/3`, `poke 2 3 4 terra/glass [+1b]` | `(0,F)` tested | — (starts by 1u) |
| `pat7_q3` | 46 | 16 | 4 | yes | 0 | — | none (`kicks` fail) | — |
| `pat7_q4` | 46 | 16 | 3 | yes | 0 | — | `(0,F),(0,T)` | `16..32` |
| `pat7m_q0` | 46 | 16 | 0 | yes | **9** | `update 0 3 2` (steady@46), `poke -1 3 2 glass/slime [+1b]`, `temp_poke -1 3 2 terra rm@1/3/6` | `(0,F),(0,T)` | — (starts by 1u) |

## Best Engines for Chain-Starting Search

1. **`e48_q4` / `e48_bundle` (48b, PL15)** — side-face trigger `(0,1,2)` / `(4,1,2)`; lowest push limit of any 4-in-15 engine!
2. **`e48_q3` (48b, PL15)** — bottom-face trigger `(3,0,1)`, 14 valid 1-update triggers including `pulse 2 0 1`!
3. **`fm987_q4` (45b, PL16)** and **`v2_q4` (45b, PL16)** — lightest 1-update 4-in-15 engines (45 blocks), side-face trigger `(4,3,2)`!
4. **`pat7_q0` (46b, PL16)** — triggers on BOTH side `(5,3,2)` AND top `(4,4,2)`, tolerates a permanently placed block!
5. **`pat7_q2` (46b, PL16)** — **front `+z` face** trigger `(2,2,4)` / `(3,2,4)`, 16 valid 1-update triggers (ideal for sweep-by starts)!
6. **`pingu46` (46b, PL16)** and **`pingu987` (48b, PL16)** — Pingu's original 1-poke self-starting poses.
7. **`fm987_os46` (46b, PL16)** — already includes a stationary/attached redstone trigger block; starts with `update 0 3 2`.

Note: `q1/q2/q3` failures on `.kicks` are simply because `imp_*.txt` lists `shots[0][0] == T` in an arbitrary piston order without all required simultaneous events at that slot boundary (as shown by `e48_q3` and `pat7_q2` working cleanly from a single `update`!).
