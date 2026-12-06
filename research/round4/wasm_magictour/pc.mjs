// run one engine a few times so that `node --no-liftoff --print-wasm-code` dumps its TurboFan code
//   node --no-liftoff --print-wasm-code pc.mjs <module.wasm> <engine name>
import fs from 'node:fs';
const { instance } = await WebAssembly.instantiate(fs.readFileSync(process.argv[2]), {});
const ex = instance.exports;
const lines = fs.readFileSync('/home/user/sudoku-solver-rust/third_party/tdoku/data/puzzles3_magictour_top1465', 'latin1').split('\n').filter((l) => l.length >= 81 && l[0] !== '#').map((l) => l.slice(0, 81));
const n = lines.length; const puz = Buffer.from(lines.join(''), 'latin1');
const name = process.argv[3];
const ip = ex.in_ptr();
new Uint8Array(ex.memory.buffer, ip, 81).set(Buffer.from(name, 'latin1'));
const id = ex.make_engine(name.length);
if (id === 0xffffffff) throw new Error('unknown engine');
for (let k = 0; k < 60; k++) { const p = ex.batch_reserve(n); new Uint8Array(ex.memory.buffer).set(puz, p); ex.solve_batch(id, n, 2); }
