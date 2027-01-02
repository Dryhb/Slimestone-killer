#!/usr/bin/env python3
"""convert.py IN OUT : between schematics and machine .txt files.
IN .litematic or .schematic (MCEdit numbers) -> OUT .txt; IN .txt -> OUT .litematic. Triggers of a .txt are left out."""
import gzip, pathlib, struct, sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
# The litematic reader of the website.
web = {"__file__": str(ROOT / "py/serve.py")}
exec((ROOT / "py/serve.py").read_text().split('if sys.argv[1:2] == ["--text"]')[0], web)
DIRS = ["down", "up", "north", "south", "west", "east"]


def schematic(data):
    nbt = web["Nbt"](gzip.decompress(data))
    kind = nbt.number("b")
    nbt.text()
    root = nbt.value(kind)
    width, length = root["Width"], root["Length"]
    out = []
    for i, (block, meta) in enumerate(zip(root["Blocks"], root["Data"])):
        at = f"{i % width} {i // (width * length)} {i // width % length}"
        face = DIRS[meta & 7] if meta & 7 < 6 else "?"
        if block == 0:
            continue
        if block == 165:
            out.append(f"{at} slime_block")
        elif block == 218:
            out.append(f"{at} observer facing={face} powered={meta >> 3 & 1}")
        elif block in (29, 33):
            out.append(f"{at} piston sticky={int(block == 29)} facing={face} extended={meta >> 3 & 1}")
        else:
            raise ValueError(f"block number {block} is not known here")
    return "".join(line + "\n" for line in out)


def tag(kind, name, payload):
    return struct.pack(">bH", kind, len(name.encode())) + name.encode() + payload


def text(s):
    return struct.pack(">H", len(s.encode())) + s.encode()


def compound(*tags):
    return b"".join(tags) + b"\0"


def number(name, v):
    return tag(3, name, struct.pack(">i", v))


def vector(name, v):
    return tag(10, name, compound(*(number(a, n) for a, n in zip("xyz", v))))


def litematic(machine, name):
    blocks = {}
    for line in machine.splitlines():
        part = line.split()
        if not part or not part[0].lstrip("-").isdigit():
            continue
        props = dict(p.split("=") for p in part[4:])
        for key in ("sticky",):
            sticky = props.pop(key, None)
        block = part[3]
        if block == "piston" and sticky == "1":
            block = "sticky_piston"
        for key in ("extended", "powered"):
            if key in props:
                props[key] = "true" if props[key] == "1" else "false"
        blocks[tuple(map(int, part[:3]))] = (block, tuple(sorted(props.items())))
    low = [min(p[a] for p in blocks) for a in range(3)]
    size = [max(p[a] for p in blocks) - low[a] + 1 for a in range(3)]
    palette = [("air", ())] + sorted(set(blocks.values()))
    bits = max(2, (len(palette) - 1).bit_length())
    volume = size[0] * size[1] * size[2]
    packed = 0
    for (x, y, z), block in blocks.items():
        i = (y - low[1]) * size[0] * size[2] + (z - low[2]) * size[0] + (x - low[0])
        packed |= palette.index(block) << (i * bits)
    words = (volume * bits + 63) // 64
    states = struct.pack(">i", words) + b"".join(struct.pack(">Q", packed >> (64 * i) & (1 << 64) - 1) for i in range(words))

    def entry(block, props):
        tags = [tag(8, "Name", text("minecraft:" + block))]
        if props:
            tags.append(tag(10, "Properties", compound(*(tag(8, k, text(v)) for k, v in props))))
        return compound(*tags)

    def empty(name):
        return tag(9, name, struct.pack(">bi", 10, 0))

    region = compound(
        vector("Position", (0, 0, 0)), vector("Size", size),
        tag(9, "BlockStatePalette", struct.pack(">bi", 10, len(palette)) + b"".join(entry(*p) for p in palette)),
        tag(12, "BlockStates", states), empty("Entities"), empty("TileEntities"), empty("PendingBlockTicks"), empty("PendingFluidTicks"))
    meta = compound(tag(8, "Name", text(name)), tag(8, "Author", text("Slimestone-killer")), number("RegionCount", 1),
                    number("TotalBlocks", len(blocks)), number("TotalVolume", volume), vector("EnclosingSize", size))
    # 3955 is the data version of 1.21.1: Litematica brings older data up to date.
    root = compound(number("MinecraftDataVersion", 3955), number("Version", 6), tag(10, "Metadata", meta),
                    tag(10, "Regions", compound(tag(10, name, region))))
    return gzip.compress(tag(10, "", root))


if __name__ == "__main__":
    source, target = map(pathlib.Path, sys.argv[1:3])
    if source.suffix == ".txt":
        target.write_bytes(litematic(source.read_text(), target.stem))
    elif source.suffix == ".litematic":
        target.write_text(web["litematic"](source.read_bytes())[0])
    else:
        target.write_text(schematic(source.read_bytes()))
