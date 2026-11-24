// Drive web/bench.html in headless Chromium at given CPU throttles (needs the playwright package).
//   node web/bench-run.cjs [--web DIR] [--wasm DIR] [--plain fickle.wasm] [--prof fickle-prof.wasm]
//        [--throttle 1,4] [--sizes 96x60,128x80,256x160] [--seed 21] [--days 360] [--rounds 3] [--out FILE.json]
// --web is the folder with bench.html and bench.js (default: this folder); --wasm the folder the
// wasm builds are served from (default: the same). The page is served cross-origin isolated, so
// performance.now() is fine-grained.
const http = require('http');
const fs = require('fs');
const path = require('path');
const { chromium } = require('playwright');

const a = process.argv.slice(2);
const arg = (k, d) => { const i = a.indexOf('--' + k); return i >= 0 ? a[i + 1] : d; };
const webDir = arg('web', __dirname);
const wasmDir = arg('wasm', webDir);
const plain = arg('plain', 'fickle.wasm');
const prof = arg('prof', 'fickle-prof.wasm');
const throttles = arg('throttle', '1,4').split(',').map(Number);
const sizes = arg('sizes', '96x60,128x80,256x160');
const seed = arg('seed', '21');
const days = arg('days', '360');
const rounds = arg('rounds', '3');
const out = arg('out', '');

const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm' };
const server = http.createServer((req, res) => {
  const name = path.basename(decodeURIComponent(req.url.split('?')[0]));
  const file = path.join(name.endsWith('.wasm') ? wasmDir : webDir, name);
  fs.readFile(file, (err, data) => {
    if (err) { res.writeHead(404); res.end(); return; }
    res.writeHead(200, { 'Content-Type': types[path.extname(file)] || 'application/octet-stream', 'Cross-Origin-Opener-Policy': 'same-origin', 'Cross-Origin-Embedder-Policy': 'require-corp', 'Cache-Control': 'no-store' });
    res.end(data);
  });
});

(async () => {
  await new Promise(r => server.listen(0, r));
  const port = server.address().port;
  const browser = await chromium.launch();
  const all = {};
  for (const t of throttles) {
    const page = await browser.newPage();
    const cdp = await page.context().newCDPSession(page);
    await cdp.send('Emulation.setCPUThrottlingRate', { rate: t });
    page.on('console', m => { if (m.type() === 'error') console.error('page:', m.text()); });
    const url = `http://127.0.0.1:${port}/bench.html?auto=1&sizes=${sizes}&seed=${seed}&days=${days}&rounds=${rounds}&wasm=${plain}&prof=${prof}`;
    const t0 = Date.now();
    await page.goto(url);
    await page.waitForFunction(() => window.RESULT || window.RESULT_ERROR, null, { timeout: 0, polling: 1000 });
    const err = await page.evaluate(() => window.RESULT_ERROR || null);
    if (err) console.error('throttle', t, 'error', err);
    const isolated = await page.evaluate(() => self.crossOriginIsolated);
    all[t] = await page.evaluate(() => window.RESULT);
    console.error(`throttle ${t}x done in ${((Date.now() - t0) / 1000).toFixed(0)} s (cross-origin isolated: ${isolated}, load ${require('os').loadavg()[0].toFixed(1)})`);
    await page.close();
  }
  await browser.close();
  server.close();
  const text = JSON.stringify({ when: new Date().toISOString(), load: require('os').loadavg(), plain, prof, seed, days, results: all }, null, 1);
  if (out) fs.writeFileSync(out, text);
  else console.log(text);
})();
