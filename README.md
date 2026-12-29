# Slimestone-killer

Related projects: the [Flying Machine DB](https://github.com/KK-mp4/fmdb) by KK-mp4 and the [Bedrock flying machine simulator](https://github.com/77Tigers/FastFlyingMachineSimulatorMCBE) by 77Tigers.

A program that designs Minecraft flying machines (Java 26.3). It goes from a **graph** (which segment pushes or pulls which) to a **timing** to **real blocks**, and
flies every result in a simulator.

**The goal:** a machine faster than 5 blocks per second at push limit 12, the limit of the unmodded game.

## Where it stands (project halted 2026-12-28)

| speed | lightest engine here | push limit (PL) |
|---|---|---|
| 4.44 b/s | `search/suite/2in9_exp_pl8_25b.layout` | 8 |
| 5.00 b/s | `search/suite/3in12_pl12.layout` | 12 |
| 5.33 b/s | `search/suite/fm987_4in15_4in15_pl16.layout` | 16 |
| 5.56 b/s | `search/suite/5in18_pl20.layout` | 20 |

Nothing under PL 16 flies above 5 b/s yet. The best lead is a chain by Pingu that runs at 5.33 b/s with PL 12, but its two ends are open, so it is not yet an
engine. State, ideas and next steps: [docs/README.md](docs/README.md).

All results are from the simulator here, not from the game.

## Look at the machines

```bash
python3 -m http.server 8126 --bind 127.0.0.1 --directory web
```

Then open http://localhost:8126. **B** opens the bank of machines (3D view, carry graph, timing table, `.litematic` export), **P** the chart of speed against push limit.

## Put it on GitHub Pages

The website is plain files, with nothing to build or test. `./publish.sh` pushes only `web/`, as last committed, to the branch `gh-pages`; the rest of the project stays on your computer. GitHub Pages is free for a public repository.

1. Make an empty public repository on github.com.
2. Tell git where it is (once):

```bash
git remote add pages git@github.com:YOUR-NAME/REPOSITORY.git
```

3. Publish, and again after every change you commit:

```bash
./publish.sh
```

4. Once: in the repository's *Settings → Pages*, choose *Deploy from a branch*, then `gh-pages` and `/ (root)`. The site is then at `https://YOUR-NAME.github.io/REPOSITORY/`.

## Build

You need Rust, `gcc` and Python 3. `env.sh` uses a Rust toolchain in `.toolchain/`, which is not in git: without one, use your own `cargo` and skip the first line.

```bash
source env.sh
```

```bash
cargo build --release --manifest-path tools/Cargo.toml --target-dir target
```

Tests:

```bash
cargo test --release --manifest-path tools/Cargo.toml --target-dir target
```

```bash
cargo test --release --manifest-path jsim/Cargo.toml --target-dir target
```

## Use

`target/release/graph-construct` without arguments lists all commands. The main ones:

| command | what it does |
|---|---|
| `graph "A>B, B<A"` | graph to machine |
| `evolve MOVES CYCLE` | looks for light machines by changing graphs |
| `explore FLYER SECONDS` | looks for a lighter machine of the same speed |
| `fly FLYER` | does it fly, and how is it started? |
| `convert FILE.layout OUT.txt` | a layout as blocks and their start (and back) |
| `catalog [TEXT]` | the known machines of the community |

`./search.py` searches on and on and keeps what it finds in `search/`. `target/release/site` writes the website's data (`web/data.js`) anew.

## Folders

| folder | what is in it |
|---|---|
| `engine/` | the game's block mechanics, in C |
| `jsim/` | Rust wrapper around the engine |
| `tools/` | the builder, `graph-construct` and other tools |
| `catalog/` | known machines |
| `search/`, `flyers/` | machines found here (`search/pingu/`: Pingu's) |
| `web/` | the website |
| `cases/`, `py/` | test cases and scripts |
| `docs/` | notes, ideas and findings |
| `From_Pingu/` | files as Pingu sent them (kept out of git) |

More: [PROGRESS.md](PROGRESS.md) (history and rules of the model), [BLOCK_BUILDING_PLAN.md](BLOCK_BUILDING_PLAN.md) (plan for the builder).

The screenshots and texts of Discord talks that some notes mention are kept out of git.

## Credits

- **Pingu:** the engine family in `search/pingu/` and the chains in `From_Pingu/` (kept out of git).
- **[Flying Machine DB](https://github.com/KK-mp4/fmdb)** (AGPL-3.0): the machines in `catalog/`; each maker is named in `catalog/index.tsv`.
- The builder is a port of a Bedrock Edition flying machine solver to Java.
