# Known Java machines

Out of [Flying Machine DB](https://github.com/KK-mp4/fmdb) (fmdb, AGPL-3.0; the machines are by the people named in `index.tsv`), commit `6f6f1f5353fc8b751c8c6023e155de28323c1689`.
Written by `py/update_catalog.py`; do not edit by hand.

- `index.tsv`: a line for each way (mode) in which a machine flies: how far (x y z) in a cycle of so many gt, `pl` the push limit that it needs, `in26` whether fmdb
  saw the same in its 26.3 engine and `pl26` the push limit there, and who made it.
- `machines/FM-ID.txt` (`FM-ID.MODE.txt` if there are several modes): the blocks, then what starts it (`jsim::Trigger`; "at 3 .." is 3 gt later).

`graph-construct catalog` lists them, `graph-construct catalog --check` flies them in the engine. Every command that takes a flyer also takes `FM-2` or `FM-407.2`.
