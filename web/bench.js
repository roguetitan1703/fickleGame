// Fickle speed bench: makes a world, steps it, and times each part. Results go on the page and
// into window.RESULT (for scripted runs, see out/fast/bench.cjs in the main checkout's notes).
'use strict';
const PHASES = ['ground', 'run out', 'run in', 'heat', 'evaporate', 'blow', 'rain', 'seep', 'gw out', 'gw in', 'life', 'gw prep', '', '', 'begin', 'serial'];
const LAND = ['skeleton', 'prep', 'route', 'cut', 'creep', 'final route', 'material'];
const q = new URLSearchParams(location.search);
const P = {
  sizes: (q.get('sizes') || '96x60,128x80,256x160').split(',').map(s => s.split('x').map(Number)),
  seed: Number(q.get('seed') || 21),
  days: Number(q.get('days') || 360),
  wasm: q.get('wasm') || 'fickle.wasm',
  prof: q.get('prof') || 'fickle-prof.wasm',
  rounds: Number(q.get('rounds') || 3),
};
const $ = id => document.getElementById(id);
const say = s => { $('status').textContent = s; };
const pause = () => new Promise(r => setTimeout(r, 0));
const bytesOf = {};

async function load(url, prof) {
  if (!bytesOf[url]) {
    const r = await fetch(url);
    if (!r.ok) throw new Error(url + ': ' + r.status);
    bytesOf[url] = await r.arrayBuffer();
  }
  const env = prof ? { fk_clock_ms: () => performance.now() } : {};
  return (await WebAssembly.instantiate(bytesOf[url], { env })).instance.exports;
}

// Make a world in stages, timing each from outside. The land is built in one call.
function make(X, w, h, seed) {
  X.fk_map_size(w, h);
  const t = { land: 0, setup: 0, warm: 0 };
  let t0 = performance.now();
  X.fk_make_begin(seed, 0, 1, 0, 0.21, 0, 1);
  while (X.fk_make_stage() < 2) X.fk_make_step(1e9);
  t.land = performance.now() - t0;
  t0 = performance.now();
  X.fk_make_step(1); // stage 2: the world set up from the land
  t.setup = performance.now() - t0;
  t0 = performance.now();
  while (X.fk_make_stage() < 4) X.fk_make_step(100000);
  t.warm = performance.now() - t0;
  t.id = X.fk_make_id();
  t.total = t.land + t.setup + t.warm;
  return t;
}

async function one(w, h) {
  const r = { w, h, seed: P.seed, days: P.days };
  // Plain build: totals.
  let X = await load(P.wasm, false);
  const m = make(X, w, h, P.seed);
  Object.assign(r, { land_ms: m.land, setup_ms: m.setup, warm_ms: m.warm, make_ms: m.total, hash_made: X.fk_hash(m.id) });
  X.fk_step(m.id, 30);
  // Several rounds of the same days, each from a copy of the world, so a slow moment shows.
  const per = [];
  for (let k = 0; k < P.rounds; k++) {
    const id = X.fk_fork(m.id);
    const t0 = performance.now();
    X.fk_step(id, P.days);
    per.push((performance.now() - t0) / P.days);
    if (k === 0) r.hash_stepped = X.fk_hash(id);
    X.fk_drop_last();
    await pause();
  }
  r.ms_day_all = per;
  r.ms_day = Math.min(...per);
  r.ms_day_median = per.slice().sort((a, b) => a - b)[Math.floor(per.length / 2)];
  r.mem_mb = X.memory.buffer.byteLength / 1048576;
  X = null;
  await pause();
  // Profiled build: where the time goes.
  if (P.prof !== 'none') {
    let Y;
    try { Y = await load(P.prof, true); } catch (e) { r.prof_error = String(e); return r; }
    Y.fk_prof_reset();
    const pm = make(Y, w, h, P.seed);
    r.land_phases = {};
    LAND.forEach((n, k) => { r.land_phases[n] = Y.fk_prof(16 + k); });
    r.warm_phases = {};
    PHASES.forEach((n, k) => { if (n) r.warm_phases[n] = Y.fk_prof(k); });
    Y.fk_step(pm.id, 30);
    Y.fk_prof_reset();
    const t0 = performance.now();
    Y.fk_step(pm.id, P.days);
    r.prof_ms_day = (performance.now() - t0) / P.days;
    r.phases = {};
    PHASES.forEach((n, k) => { if (n) r.phases[n] = Y.fk_prof(k) / P.days; });
  }
  return r;
}

function fmt(v, d = 2) { return typeof v === 'number' ? v.toFixed(d) : String(v); }

function show(rs) {
  let s = '<table><tr><th>map</th><th>land s</th><th>set-up s</th><th>warm-up s</th><th>make s</th><th>ms/day (min)</th><th>median</th><th>days/s</th><th>memory MB</th></tr>';
  for (const r of rs) s += `<tr><td>${r.w}x${r.h}</td><td>${fmt(r.land_ms / 1000)}</td><td>${fmt(r.setup_ms / 1000)}</td><td>${fmt(r.warm_ms / 1000)}</td><td>${fmt(r.make_ms / 1000)}</td><td>${fmt(r.ms_day, 3)}</td><td>${fmt(r.ms_day_median, 3)}</td><td>${fmt(1000 / r.ms_day, 0)}</td><td>${fmt(r.mem_mb, 1)}</td></tr>`;
  s += '</table>';
  if (rs[0] && rs[0].phases) {
    s += '<table><tr><th>ms per day by phase</th>' + rs.map(r => `<th>${r.w}x${r.h}</th>`).join('') + '</tr>';
    for (const n of PHASES.filter(Boolean)) s += `<tr><td>${n}</td>` + rs.map(r => `<td>${fmt(r.phases[n], 3)}</td>`).join('') + '</tr>';
    s += '<tr><td>whole day (profiled build)</td>' + rs.map(r => `<td>${fmt(r.prof_ms_day, 3)}</td>`).join('') + '</tr></table>';
    s += '<table><tr><th>land build, s</th>' + rs.map(r => `<th>${r.w}x${r.h}</th>`).join('') + '</tr>';
    for (const n of LAND) s += `<tr><td>${n}</td>` + rs.map(r => `<td>${fmt(r.land_phases[n] / 1000)}</td>`).join('') + '</tr>';
    s += '</table>';
  }
  $('out').innerHTML = s + '<pre class="dim">' + JSON.stringify(rs, null, 1) + '</pre>';
}

async function run() {
  $('go').disabled = true;
  const rs = [];
  window.RESULT = null;
  try {
    for (const [w, h] of P.sizes) {
      say(`making and stepping ${w}x${h}...`);
      await pause();
      rs.push(await one(w, h));
      show(rs);
    }
    say('done');
  } catch (e) {
    say('failed: ' + e);
    window.RESULT_ERROR = String(e && e.stack || e);
  }
  window.RESULT = rs;
  $('go').disabled = false;
}

$('go').onclick = run;
if (q.get('auto')) run();
