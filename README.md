# Slimestone-killer

**[Browse the flying machines in your browser](https://dryhb.github.io/Slimestone-killer/)**: 3D view, carry graph, timing table and `.litematic` download. Nothing to install.

Related projects: the [Flying Machine DB](https://github.com/KK-mp4/fmdb) by KK-mp4 and the [Bedrock flying machine simulator](https://github.com/77Tigers/FastFlyingMachineSimulatorMCBE) by 77Tigers.

A program that designs Minecraft flying machines (Java 26.3). It goes from a **graph** (which segment pushes or pulls which) to a **timing** to **real blocks**, and
flies every result in a simulator.

**The goal:** a machine faster than 5 blocks per second at push limit 12, the limit of the unmodded game.

## Where it stands (speed goal halted 2026-12-28)

| speed | lightest engine here (click to view it) | push limit (PL) |
|---|---|---|
| 4.44 b/s | [2in9_exp_pl8_25b](https://dryhb.github.io/Slimestone-killer/#2in9_exp_pl8_25b) | PL8 |
| 5.00 b/s | [3in12_pl12](https://dryhb.github.io/Slimestone-killer/#3in12_pl12) | PL12 |
| 5.33 b/s | [fm987_4in15_4in15_pl16](https://dryhb.github.io/Slimestone-killer/#fm987_4in15_4in15_pl16) | PL16 |
| 5.56 b/s | [5in18_pl20](https://dryhb.github.io/Slimestone-killer/#5in18_pl20) | PL20 |

Nothing under push limit 16 flies above 5 b/s yet. The best lead is a chain by Pingu that runs at 5.33 b/s with PL12-37, but its two ends are open, so it is not yet an
engine. State, ideas and next steps: [docs/README.md](docs/README.md).

Push limits are written like this: `PL12` needs 12 or more, `PL12#` exactly 12, `PL13-30` from 13 to 30, `PL9.12.15` one of these, `PL9-10.13-15` one of these ranges
(`17+` ends a list that has no end). A limit that is set, for the game or a search, is written "push limit 12".

All results are from the simulator here, not from the game.

**Since then** (2027-01-01): [speeds/](speeds/README.md) builds engines for the speeds the Flying Machine DB did not have (open problem 13), at push limit 12: all 147 of
"1 block in T gt", 41 of 190 of "2 blocks in T gt". [diagonal/](diagonal/README.md) is about engines that fly in all three axes at once.

## Look at the machines

On the website: <https://dryhb.github.io/Slimestone-killer/>. **B** opens the bank of machines, **P** the chart of speed against push limit. A machine's name after `#` links straight to it.

The layout files are in `search/suite/`. To run the website on your own computer:

```bash
python3 py/serve.py
```

Then open http://localhost:8126.

**Import** adds a machine from a `.litematic`, `.layout` or machine `.txt` file, also on the public website: the engine runs in your browser, flies it, finds what starts it and its lowest push limit, and the page
keeps it in your browser. The file is not sent anywhere. The engine there is `web/import.wasm`: after a change to the engine or the importer, build it again with `wasm/build.sh` (needs Rust's `wasm32-wasip1` target and
[wasi-sdk](https://github.com/WebAssembly/wasi-sdk/releases) in `.toolchain/`) and commit it.

**Add to database** (on an imported machine) opens GitHub with a new file in `search/imported/`, which the visitor proposes as a pull request. Every other imported machine can be ticked to go along, as one `.bundle` file. A check on the pull request flies it and says the push limit
([check-machines.yml](.github/workflows/check-machines.yml)). After a merge the website makes the bank anew by itself. By hand: add `search/imported/NAME.txt` (first line `# whose it is`; from a schematic:
`python3 py/serve.py --text FILE.litematic`).

The website is the plain files in `web/`. Every push to `main` makes `web/data.js` anew from all machine files and publishes it on GitHub Pages ([static.yml](.github/workflows/static.yml)).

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
| `search/`, `flyers/` | machines found here (`search/pingu/`: Pingu's, `search/imported/`: others') |
| `web/` | the website |
| `speeds/` | the search for missing speeds, with its own tools and local web page |
| `diagonal/` | diagonal engines |
| `scratch/` | the list of missing speeds (`missing_speeds.md`) |
| `cases/`, `py/` | test cases and scripts |
| `docs/` | notes, ideas and findings |
| `From_Pingu/` | files as Pingu sent them (kept out of git) |

More: [PROGRESS.md](PROGRESS.md) (history and rules of the model), [BLOCK_BUILDING_PLAN.md](BLOCK_BUILDING_PLAN.md) (plan for the builder).

The screenshots and texts of Discord talks that some notes mention are kept out of git.

## Credits

- **Pingu:** the engine family in `search/pingu/` and the chains in `From_Pingu/` (kept out of git).
- **[Flying Machine DB](https://github.com/KK-mp4/fmdb)** (AGPL-3.0): the machines in `catalog/`; each maker is named in `catalog/index.tsv`.
- The builder is a port of a Bedrock Edition flying machine solver to Java.
