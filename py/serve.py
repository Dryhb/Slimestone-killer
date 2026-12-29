#!/usr/bin/env python3
"""The website on this computer, with "Import": it flies a .litematic, .layout or machine .txt file in the engine and answers with a machine for the page.

    python3 py/serve.py [PORT]                  http://localhost:8126
    python3 py/serve.py --text FILE.litematic   prints it as a machine file

Needs `target/release/import` (cargo build, see README.md). Only this computer can reach it, and nothing is written into the project.
"""
import gzip, http.server, io, json, pathlib, re, shutil, struct, subprocess, sys, tempfile, threading, urllib.parse

ROOT = pathlib.Path(__file__).resolve().parent.parent
TOOL = ROOT / "target/release/import"
PORT = 8126
MOST_FILE, MOST_NBT, MOST_BLOCKS = 1 << 20, 8 << 20, 500
BUSY = threading.Lock()


class Nbt:
    def __init__(self, data):
        self.data = io.BytesIO(data)

    def take(self, n):
        out = self.data.read(n)
        if n < 0 or len(out) != n:
            raise ValueError("the file is cut off")
        return out

    def number(self, f):
        return struct.unpack(">" + f, self.take(struct.calcsize(">" + f)))[0]

    def text(self):
        return self.take(self.number("H")).decode("utf-8", "replace")

    def value(self, kind, depth=0):
        if depth > 32:
            raise ValueError("the file is nested too deeply")
        if 1 <= kind <= 6:
            return self.number("bhiqfd"[kind - 1])
        if kind == 7:
            return self.take(self.number("i"))
        if kind == 8:
            return self.text()
        if kind == 9:
            inner, n = self.number("b"), self.number("i")
            if inner == 0 and n:
                raise ValueError("a bad list")
            return [self.value(inner, depth + 1) for _ in range(n)]
        if kind == 10:
            out = {}
            while (inner := self.number("b")):
                name = self.text()
                out[name] = self.value(inner, depth + 1)
            return out
        if kind in (11, 12):
            n, f = self.number("i"), "i" if kind == 11 else "Q"
            return list(struct.unpack(f">{n}{f}", self.take(n * struct.calcsize(f))))
        raise ValueError("this is not a litematic")


def line(name, props):
    """A block of a litematic as a machine file has it (see jsim/src/lib.rs)."""
    if name in ("piston", "sticky_piston"):
        return f"piston sticky={int(name == 'sticky_piston')} facing={props['facing']} extended={int(props.get('extended') == 'true')}"
    if name == "piston_head":
        return f"piston_head sticky={int(props.get('type') == 'sticky')} facing={props['facing']} short=0"
    if name.endswith("_glazed_terracotta"):
        name = "cyan_glazed_terracotta"
    plain = {"true": "1", "false": "0"}
    return " ".join([name] + [f"{k}={plain.get(v, v)}" for k, v in props.items() if re.fullmatch(r"\w+", k) and re.fullmatch(r"\w+", v)])


def litematic(data):
    """The blocks as a machine file, and what the file says it is."""
    with gzip.GzipFile(fileobj=io.BytesIO(data)) as f:
        raw = f.read(MOST_NBT + 1)
    if len(raw) > MOST_NBT:
        raise ValueError("the schematic is too large")
    nbt = Nbt(raw)
    if nbt.number("b") != 10:
        raise ValueError("this is not a litematic")
    nbt.text()
    root, out = nbt.value(10), {}
    for region in root["Regions"].values():
        size = [region["Size"][a] for a in "xyz"]
        # A negative size counts from the other corner.
        corner = [region["Position"][a] + min(s + 1, 0) for a, s in zip("xyz", size)]
        x_size, y_size, z_size = (abs(s) for s in size)
        palette, longs = region["BlockStatePalette"], region["BlockStates"]
        bits = max(2, (len(palette) - 1).bit_length())
        if x_size * y_size * z_size * bits > len(longs) * 64:
            raise ValueError("the block list is too short")
        for i in range(x_size * y_size * z_size):
            word, shift = divmod(i * bits, 64)
            value = longs[word] >> shift
            if shift + bits > 64:
                value |= longs[word + 1] << (64 - shift)
            state = palette[value & ((1 << bits) - 1)]
            name = state["Name"].removeprefix("minecraft:")
            if name in ("air", "cave_air", "void_air"):
                continue
            at = (corner[0] + i % x_size, corner[1] + i // (x_size * z_size), corner[2] + i // x_size % z_size)
            out[at] = line(name, state.get("Properties", {}))
            if len(out) > MOST_BLOCKS:
                raise ValueError(f"more than {MOST_BLOCKS} blocks")
    about = root.get("Metadata", {})
    note = ", by ".join(str(about[k]) for k in ("Name", "Author") if about.get(k))
    return "".join(f"{x} {y} {z} {block}\n" for (x, y, z), block in sorted(out.items())), note


def clean(text, most):
    """Other people's words end up in the page: only harmless characters stay."""
    return re.sub(r"[^A-Za-z0-9 _.,()+-]", "", text)[:most].strip()


def machine(filename, data):
    stem, _, ending = filename.rpartition(".")
    ending = ending.lower()
    if ending not in ("litematic", "layout", "txt"):
        raise ValueError("choose a .litematic, .layout or machine .txt file")
    note = ""
    if ending == "litematic":
        text, note = litematic(data)
        ending = "txt"
    else:
        text = data.decode("utf-8")
    name = re.sub(r"[^A-Za-z0-9_.-]+", "_", stem)[:60].strip("_.") or "imported"
    note = clean(note or f"imported from {filename}", 120)
    if not TOOL.exists():
        raise ValueError("target/release/import is not built yet (see README.md)")
    with tempfile.TemporaryDirectory() as folder:
        path = pathlib.Path(folder) / f"machine.{ending}"
        path.write_text(text)
        limit = ["taskset", "-c", "0-5"] if shutil.which("taskset") else []
        try:
            done = subprocess.run([*limit, str(TOOL), str(path), name, note], capture_output=True, text=True, timeout=120)
        except subprocess.TimeoutExpired:
            raise ValueError("the engine needed more than 2 minutes") from None
    if done.returncode == 101:
        raise ValueError("the engine could not read this machine")
    if done.returncode:
        raise ValueError(done.stderr.strip()[-300:] or "the engine failed")
    return json.loads(done.stdout)


class Handler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(ROOT / "web"), **kwargs)

    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def answer(self, code, what):
        body = json.dumps(what).encode()
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def local(self):
        # A name of another site that points here is refused.
        return self.headers.get("Host") in (f"localhost:{PORT}", f"127.0.0.1:{PORT}")

    def do_GET(self):
        if not self.local():
            return self.send_error(403)
        if self.path == "/api/import":
            return self.answer(200, {"ok": True})
        super().do_GET()

    def do_POST(self):
        url = urllib.parse.urlsplit(self.path)
        # Other sites cannot send this header without being asked first, and they are never told yes.
        if not self.local() or url.path != "/api/import" or self.headers.get("X-Slimestone") != "import":
            return self.send_error(403)
        try:
            size = int(self.headers.get("Content-Length", "0"))
            if not 0 < size <= MOST_FILE:
                raise ValueError("the file is empty or larger than 1 MB")
            data = self.rfile.read(size)
            filename = urllib.parse.parse_qs(url.query).get("name", [""])[0]
            with BUSY:
                out = machine(filename, data)
        except ValueError as e:
            return self.answer(400, {"error": str(e)})
        except (KeyError, IndexError, TypeError, OSError, EOFError, struct.error):
            return self.answer(400, {"error": "the file is broken or not a litematic"})
        self.answer(200, out)


if sys.argv[1:2] == ["--text"]:
    # Only the conversion: a litematic as the machine file that search/imported/ takes.
    text, about = litematic(pathlib.Path(sys.argv[2]).read_bytes())
    print(f"# {clean(about, 120)}\n{text}", end="")
else:
    PORT = int(sys.argv[1]) if len(sys.argv) > 1 else PORT
    print(f"http://localhost:{PORT}", flush=True)
    http.server.ThreadingHTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
