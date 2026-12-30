#!/usr/bin/env python3
"""Export a machine .txt file to a full Litematica-compliant .litematic schematic."""
import sys, time
sys.path.insert(0, "py")
import nbt


def parse_txt(path):
    blocks = []
    for line in open(path):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split()
        if parts[0] in ("extend", "update", "fire", "pulse", "power", "poke", "at", "noauto"):
            continue
        x, y, z, name = int(parts[0]), int(parts[1]), int(parts[2]), parts[3]
        props = {}
        sticky = False
        for kv in parts[4:]:
            k, v = kv.split("=")
            if name == "piston" and k == "sticky":
                sticky = (v == "1")
            elif k in ("extended", "powered", "open", "in_wall", "lit", "short"):
                props[k] = "true" if v == "1" else "false"
            else:
                props[k] = v
        if name == "piston" and sticky:
            name = "sticky_piston"
        if name == "iron_trapdoor" and "waterlogged" not in props:
            props["waterlogged"] = "false"
        blocks.append((x, y, z, name, props))
    return blocks


def write_litematic(path, name, description, blocks, data_version=3700, version=6, sub_version=1):
    min_x = min(b[0] for b in blocks)
    min_y = min(b[1] for b in blocks)
    min_z = min(b[2] for b in blocks)
    norm = [(x - min_x, y - min_y, z - min_z, n, p) for x, y, z, n, p in blocks]
    sx = max(b[0] for b in norm) + 1
    sy = max(b[1] for b in norm) + 1
    sz = max(b[2] for b in norm) + 1
    volume = sx * sy * sz

    key = lambda n, p: (n, tuple(sorted(p.items())))
    pal = [("air", ())]
    idx = {pal[0]: 0}
    arr = [0] * volume
    non_air = 0
    for x, y, z, n, p in norm:
        k = key(n, p)
        if k not in idx:
            idx[k] = len(pal)
            pal.append(k)
        pos_i = (y * sz + z) * sx + x
        if arr[pos_i] == 0:
            non_air += 1
        arr[pos_i] = idx[k]

    bits = max(2, (len(pal) - 1).bit_length())
    big = 0
    for i, v in enumerate(arr):
        big |= v << (i * bits)
    nl = (volume * bits + 63) // 64
    longs = [(big >> (64 * i)) & 0xFFFFFFFFFFFFFFFF for i in range(nl)]
    longs = [l - (1 << 64) if l >= (1 << 63) else l for l in longs]

    palette_nbt = []
    for n, props_tuple in pal:
        entry = {"Name": (nbt.STR, "minecraft:" + n)}
        if props_tuple:
            entry["Properties"] = (nbt.COMP, {k: (nbt.STR, v) for k, v in props_tuple})
        palette_nbt.append(entry)

    now_ms = int(time.time() * 1000)
    vec = lambda x, y, z: (nbt.COMP, {"x": (nbt.INT, x), "y": (nbt.INT, y), "z": (nbt.INT, z)})

    region = {
        "Position": vec(0, 0, 0),
        "Size": vec(sx, sy, sz),
        "BlockStatePalette": (nbt.LIST, (nbt.COMP, palette_nbt)),
        "BlockStates": (nbt.LARR, longs),
        "Entities": (nbt.LIST, (nbt.COMP, [])),
        "TileEntities": (nbt.LIST, (nbt.COMP, [])),
        "PendingBlockTicks": (nbt.LIST, (nbt.COMP, [])),
        "PendingFluidTicks": (nbt.LIST, (nbt.COMP, [])),
    }

    metadata = {
        "Author": (nbt.STR, "Slimestone-killer"),
        "Description": (nbt.STR, description),
        "EnclosingSize": vec(sx, sy, sz),
        "Name": (nbt.STR, name),
        "RegionCount": (nbt.INT, 1),
        "TimeCreated": (nbt.LONG, now_ms),
        "TimeModified": (nbt.LONG, now_ms),
        "TotalBlocks": (nbt.INT, non_air),
        "TotalVolume": (nbt.INT, volume),
    }

    root = {
        "MinecraftDataVersion": (nbt.INT, data_version),
        "Version": (nbt.INT, version),
        "SubVersion": (nbt.INT, sub_version),
        "Metadata": (nbt.COMP, metadata),
        "Regions": (nbt.COMP, {name: (nbt.COMP, region)}),
    }
    nbt.dump(path, root)
    print(f"Wrote {path}: {sx}x{sy}x{sz}, {non_air} blocks, palette={len(pal)}, bits={bits}, longs={nl}")


if __name__ == "__main__":
    write_litematic(
        "two_way_6_7/engine_6gt_7gt.litematic",
        "engine_6gt_7gt",
        "2-way 6gt (+X) / 7gt (-X) PL12 engine (33 blocks, 8/8 non-directional)",
        parse_txt("two_way_6_7/engine_6gt_7gt_west.txt"),
    )
    write_litematic(
        "two_way_6_7/engine_6gt_7gt_noteblock.litematic",
        "engine_6gt_7gt_noteblock",
        "2-way 6gt (+X) / 7gt (-X) PL12 engine, note_block variant (33 blocks, 8/8 non-directional)",
        parse_txt("two_way_6_7/engine_6gt_7gt_noteblock_west.txt"),
    )
