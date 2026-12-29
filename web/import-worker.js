// Flies one machine file in the engine: web/import.wasm is tools/src/bin/import.rs and the C engine (wasm/build.sh).
// It runs as a program would: the file is in a folder that only exists here, and the machine comes out as a line of JSON.
import { ConsoleStdout, File, OpenFile, PreopenDirectory, WASI } from './vendor/wasi-shim/index.js';

onmessage = async ({ data: { file, text, name, note } }) => {
  let out = '', err = '';
  try {
    const decoder = () => { const d = new TextDecoder(); return bytes => d.decode(bytes, { stream: true }); };
    const read = decoder(), readErr = decoder();
    const wasi = new WASI(['import', `/${file}`, name, note], [], [
      new OpenFile(new File([])),
      new ConsoleStdout(bytes => { out += read(bytes); }),
      new ConsoleStdout(bytes => { err += readErr(bytes); }),
      new PreopenDirectory('/', new Map([[file, new File(new TextEncoder().encode(text))]])),
    ], { debug: false });
    const program = await (await fetch(new URL('./import.wasm', import.meta.url))).arrayBuffer();
    const { instance } = await WebAssembly.instantiate(program, { wasi_snapshot_preview1: wasi.wasiImport });
    const code = wasi.start(instance);
    if (code) throw new Error(err.trim().slice(-300) || 'the engine failed');
    postMessage({ machine: JSON.parse(out) });
  } catch (e) {
    const crashed = e instanceof WebAssembly.RuntimeError;
    postMessage({ error: crashed ? 'the engine could not read this machine' : String(e.message || e) });
  }
};
