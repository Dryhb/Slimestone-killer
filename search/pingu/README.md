# Pingu's engine family

From `From_Pingu/engine-family.zip` (2026-12-29). The machines are Pingu's. Each file: the blocks of the litematic, then how it is started (a glazed terracotta is
placed against a piston; `at 6 poke .. air` takes it away again, or it stays behind and the engine never sees the machine repeat itself).
In the website's bank under the tag `Pingu-compute` (`tools/src/bin/site.rs`).

Checked in our engine (`target/release/fly --limit PL FILE`), not in the game: all fly to +z at Pingu's speed with the push limit in the name or more (`PL9` in `-PL9`), and stop one below it.
