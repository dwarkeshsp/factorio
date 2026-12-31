// The browser build's side of examples/same.rs. Run web/build.sh first, then: node web/same.mjs PLAN MINUTES
import fs from 'node:fs';
const here = f => new URL(f, import.meta.url), g = (await WebAssembly.instantiate(fs.readFileSync(here('dist/millwright.wasm')), {})).instance.exports;
const put = b => { const at = g.buffer(b.length); new Uint8Array(g.memory.buffer, at, b.length).set(b) };
const fnv = b => { let h = 0xcbf29ce484222325n; for (const x of b) h = BigInt.asUintN(64, (h ^ BigInt(x)) * 0x100000001b3n); return h.toString(16).padStart(16, '0') };
for (const f of ['pictures.json', ...fs.readdirSync(here('dist')).filter(f => /^sheet-\d+\.png$/.test(f)).sort((a, b) => parseInt(a.slice(6)) - parseInt(b.slice(6)))]) { put(fs.readFileSync(here('dist/' + f))); g.art(); }
const [plan, minutes] = process.argv.slice(2);
put(Buffer.from(JSON.stringify({ rules: null, plan: fs.readFileSync(here(`../data/plans/${plan}.json`), 'utf8') })));
if (!g.start_planned(1)) throw Error('That plan could not start.');
for (let m = 1; m <= +minutes; m++) {
  g.run(3600);
  if (m % 10 === 0) { const n = g.save(), save = fnv(new Uint8Array(g.memory.buffer, g.buffer_at(), n)), at = g.frame(); console.log(m, save, fnv(new Uint8Array(g.memory.buffer, at, 1280 * 720 * 4))) }
}
