#!/usr/bin/env node
/**
 * encre-launcher.js — interface web locale pour piloter encre-bot.js
 *   node encre-launcher.js [--port 8088]   ->   http://localhost:8088
 * Formulaire -> GO -> spawn le bot en sous-processus (avec --watch) ;
 * logs en direct (SSE), viewer en iframe, contrôles à chaud (style/plan/lead/focus/quit).
 */
'use strict';
const http = require('http');
const path = require('path');
const { spawn } = require('child_process');

let PORT = 8088;
const pi = process.argv.indexOf('--port');
if (pi > 0 && process.argv[pi + 1]) PORT = +process.argv[pi + 1] || 8080;

// ---------- état ----------
let bot = null, running = false, watchPort = 8377;
const logBuf = [], sse = new Set();
const say = (o) => {
  const s = `data: ${JSON.stringify(o)}\n\n`;
  for (const c of sse) { try { c.write(s); } catch { sse.delete(c); } }
};
const log = (line) => { logBuf.push(line); if (logBuf.length > 600) logBuf.shift(); say({ t: 'log', line }); };

// ---------- construction des args ----------
const STYLES = ['boss', 'meta', 'meta2', 'fair', 'unkillable'];
const MAPS = ['gouffre', 'sanctuaire', 'cloitre', 'maree', 'zen'];
const num = (v, d) => Number.isFinite(+v) ? +v : d;
const clean = (v, re, d) => re.test(String(v || '')) ? String(v) : d;

function buildArgs(o) {
  const a = [];
  if (o.rejoin) {
    a.push('--rejoin', String(Math.min(16, Math.max(1, num(o.rejoin, 1)))));
    const pf = clean(o.prefix, /^[A-Z0-9]{1,4}$/i, null);
    if (pf) a.push('--prefix', pf.toUpperCase());
  } else if (o.code) {
    a.push('--code', clean(o.code, /^[A-Z0-9]{1,6}$/i, '').toUpperCase());
  } else {
    a.push('--create');
  }
  a.push('--name', clean(o.name, /^[^\r\n]{1,40}$/, 'foudroyeurDeNaine'));
  a.push('--style', STYLES.includes(o.style) ? o.style : 'meta');
  if (o.autostart) a.push('--autostart', String(Math.min(600, Math.max(1, num(o.autostart, 10)))));
  if (o.lead !== '' && o.lead != null) a.push('--lead', String(Math.max(0, Math.min(20, num(o.lead, 6)))));
  if (o.range) a.push('--range', String(Math.max(20, Math.min(800, num(o.range, 150)))));
  if (o.plan) a.push('--plan', clean(o.plan, /^[a-z0-9_]+$/i, ''));
  if (o.map && MAPS.includes(o.map)) a.push('--map', o.map);
  if (o.record) a.push('--record', clean(o.record, /^[\w.:-]{1,60}$/, `rec-${Date.now()}.jsonl`));
  if (o.debug) a.push('--debug');
  a.push('--watch', String(watchPort));
  return a;
}

// ---------- process ----------
function startBot(o) {
  stopBot();
  watchPort = Math.max(1024, Math.min(65000, num(o.watchPort, 8377)));
  const args = buildArgs(o);
  bot = spawn(process.execPath, [path.join(__dirname, 'encre-bot.js'), ...args], { stdio: ['pipe', 'pipe', 'pipe'] });
  running = true;
  log(`[launcher] encre-bot ${args.join(' ')}`);
  let buf = '';
  bot.stdout.setEncoding('utf8');
  bot.stdout.on('data', (d) => { buf += d; let i; while ((i = buf.indexOf('\n')) >= 0) { log(buf.slice(0, i)); buf = buf.slice(i + 1); } });
  bot.stderr.setEncoding('utf8');
  bot.stderr.on('data', (d) => log('[err] ' + String(d).trim()));
  bot.on('close', (c) => { bot = null; running = false; log(`[launcher] bot arrêté (code ${c})`); say({ t: 'status', running: false }); });
  say({ t: 'status', running: true, watchPort });
}
function stopBot() { if (bot) { try { bot.kill('SIGINT'); } catch {} bot = null; } running = false; }
const readBody = (req, cb) => { let b = ''; req.on('data', c => b += c); req.on('end', () => cb(b)); };

// ---------- page ----------
const PAGE = `<!doctype html><meta charset="utf-8"><title>encre · launcher</title>
<style>
*{box-sizing:border-box}body{background:#0e0e12;color:#ddd;margin:0;font:13px/1.4 monospace;display:flex;height:100vh}
aside{width:330px;min-width:330px;background:#14141a;padding:14px;overflow-y:auto;border-right:1px solid #26262e}
main{flex:1;display:flex;flex-direction:column}
iframe{flex:1;border:0;background:#0a0a0a;min-height:55vh}
#log{height:32vh;overflow-y:auto;background:#0a0a0e;margin:0;padding:8px 12px;font-size:11px;white-space:pre-wrap;border-top:1px solid #26262e}
h1{font-size:16px;margin:0 0 12px;color:#fff}h2{font-size:12px;color:#889;margin:16px 0 6px;text-transform:uppercase;letter-spacing:1px}
label{display:block;color:#99a;font-size:11px;margin-top:8px}
input,select{width:100%;background:#0c0c10;border:1px solid #2c2c36;color:#ddd;padding:5px 7px;margin-top:2px;font:inherit}
input:focus,select:focus{border-color:#7a5cff;outline:none}
button{background:#2a2a38;border:1px solid #3c3c4c;color:#eee;padding:6px 10px;margin:4px 4px 0 0;cursor:pointer;font:inherit}
button:hover{background:#3a3a4e}button.acc{background:#3a2fff;border-color:#3a2fff}
button.on{outline:2px solid #ffd36a}
#go{background:#2d6a2d;border-color:#2d6a2d;font-weight:bold}#go:hover{background:#3d8a3d}
#stop{background:#6a2d2d;border-color:#6a2d2d}#stop:hover{background:#8a3d3d}
.row{display:flex;gap:8px}.row>*{flex:1}
#live{opacity:.35;pointer-events:none}#live.on{opacity:1;pointer-events:auto}
.pl{display:flex;justify-content:space-between;gap:6px;padding:3px 6px;margin:2px 0;background:#0c0c10;border:1px solid #22222c;cursor:pointer}
.pl:hover{border-color:#7a5cff}.pl.me{opacity:.5;cursor:default}
.pl .hp{color:#7d7}.pl .ac{color:#778;font-size:10px}
.st{font-size:10px;padding:2px 6px;border-radius:8px}.st.on{background:#2d6a2d}.st.off{background:#444}
</style>
<aside>
  <h1>encre · launcher</h1>
  <div><button id="go">GO</button><button id="stop">STOP</button><span id="st" class="st off">arrêté</span></div>
  <h2>Room</h2>
  <label>code (vide = créer)</label><input id="code" placeholder="4QSM" maxlength="6">
  <div class="row"><div><label>rejoin <input id="rejoinOn" type="checkbox" style="width:auto"> <span style="color:#7a5cff">OFF/ON</span></label><input id="rejoin" type="number" min="0" max="16" placeholder="sondes" disabled></div>
  <div><label>prefix</label><input id="prefix" maxlength="4" placeholder="Z4" disabled></div></div>
  <h2>Bot</h2>
  <label>nom</label><input id="name" value="foudroyeurDeNaine" maxlength="40">
  <div class="row"><div><label>style</label><select id="style"><option>meta2</option><option>meta</option><option>boss</option><option>fair</option><option>unkillable</option></select></div>
  <div><label>map (si créée)</label><select id="map"><option value="">aléatoire</option><option>gouffre</option><option>sanctuaire</option><option>cloitre</option><option>maree</option><option>zen</option></select></div></div>
  <div class="row"><div><label>lead</label><input id="lead" type="number" value="6" min="0" max="20"></div>
  <div><label>range</label><input id="range" type="number" value="150"></div>
  <div><label>autostart (s)</label><input id="autostart" type="number" placeholder="0"></div></div>
  <label>plan forcé</label><input id="plan" placeholder="jugement | danse | stunlock…">
  <div class="row"><div><label>record</label><input id="record" placeholder="session.jsonl"></div>
  <div><label>watch port</label><input id="watchPort" type="number" value="8377"></div></div>
  <label><input id="debug" type="checkbox" style="width:auto"> debug ([dbg] dans les logs)</label>
  <div id="live">
    <h2>En jeu — contrôle à chaud</h2>
    <label>style</label>
    <div id="styles"><button data-s="boss">boss</button><button data-s="meta">meta</button><button data-s="meta2">meta2</button><button data-s="fair">fair</button><button data-s="unkillable">unkillable</button></div>
    <label>focus (clic = cibler)</label><div id="players"><div class="pl">—</div></div>
    <button id="focusoff">focus : auto</button>
    <label>plan à chaud</label>
    <div class="row"><select id="hplan"><option value="">—</option><option>basic</option><option>spinx</option><option>danse</option><option>jugement</option><option>dashin</option><option>stunlock</option><option>punish</option><option>poke</option><option>ult</option><option>off</option></select>
    <button id="hplanb">appliquer</button></div>
    <label>commande libre</label>
    <div class="row"><input id="cmd" placeholder="lead 4"><button id="cmdb">envoyer</button></div>
    <button id="quit" style="margin-top:10px">quit (ferme le bot)</button>
  </div>
</aside>
<main>
  <iframe id="view"></iframe>
  <pre id="log"></pre>
</main>
<script>
const E = id => document.getElementById(id);
const logEl = E('log'), cmd = (c) => fetch('/cmd', { method: 'POST', body: c });
function opts() {
  return {
    code: E('code').value.trim(),
    rejoin: E('rejoinOn').checked ? (+E('rejoin').value || 1) : 0,
    prefix: E('rejoinOn').checked ? E('prefix').value.trim() : '',
    name: E('name').value, style: E('style').value, map: E('map').value,
    lead: E('lead').value, range: E('range').value, autostart: E('autostart').value,
    plan: E('plan').value.trim(), record: E('record').value.trim(),
    watchPort: +E('watchPort').value || 8377, debug: E('debug').checked,
  };
}
E('go').onclick = () => fetch('/start', { method: 'POST', body: JSON.stringify(opts()) });
E('stop').onclick = () => fetch('/stop', { method: 'POST' });
E('quit').onclick = () => cmd('quit');
E('focusoff').onclick = () => cmd('focus off');
E('hplanb').onclick = () => { if (E('hplan').value) cmd('plan ' + E('hplan').value); };
E('cmdb').onclick = () => { if (E('cmd').value) { cmd(E('cmd').value); E('cmd').value = ''; } };
for (const b of E('styles').querySelectorAll('button')) b.onclick = () => cmd('style ' + b.dataset.s);
E('rejoinOn').onchange = () => { E('rejoin').disabled = E('prefix').disabled = !E('rejoinOn').checked; };

// stream du bot (logs + statut)
let game = null;
const es = new EventSource('/events');
es.onmessage = (e) => {
  const m = JSON.parse(e.data);
  if (m.t === 'log') { logEl.textContent += m.line + '\\n'; logEl.scrollTop = logEl.scrollHeight; return; }
  if (m.t === 'status') {
    E('st').textContent = m.running ? 'en jeu' : 'arrêté';
    E('st').className = 'st ' + (m.running ? 'on' : 'off');
    E('live').className = m.running ? 'on' : '';
    if (m.running && m.watchPort) {
      E('view').src = 'http://localhost:' + m.watchPort;
      game?.close(); game = new EventSource('http://localhost:' + m.watchPort + '/stream');
      game.onmessage = (ge) => {
        const g = JSON.parse(ge.data);
        const el = E('players'); el.innerHTML = '';
        for (const p of g.snap?.players || []) {
          const d = document.createElement('div');
          const isBot = p.name === E('name').value;
          d.className = 'pl' + (isBot ? ' me' : '');
          d.innerHTML = '<span>' + p.name + (isBot ? ' ◈' : '') + '</span><span class="ac">' + (p.action || '') + '</span><span class="hp">' + Math.round(p.hp) + '</span>';
          if (!isBot) d.onclick = () => cmd('focus ' + p.name);
          el.appendChild(d);
        }
      };
    } else if (game) { game.close(); game = null; }
  }
};
</script>`;

// ---------- routes ----------
http.createServer((req, res) => {
  const u = new URL(req.url, 'http://x');
  if (req.method === 'GET' && u.pathname === '/') { res.writeHead(200, { 'Content-Type': 'text/html' }); return res.end(PAGE); }
  if (u.pathname === '/events') {
    res.writeHead(200, { 'Content-Type': 'text/event-stream', 'Cache-Control': 'no-cache', Connection: 'keep-alive' });
    res.write('retry: 1000\n\n'); sse.add(res);
    res.write(`data: ${JSON.stringify({ t: 'status', running, watchPort })}\n\n`);
    for (const l of logBuf) res.write(`data: ${JSON.stringify({ t: 'log', line: l })}\n\n`);
    req.on('close', () => sse.delete(res)); return;
  }
  if (req.method === 'POST' && u.pathname === '/start') {
    return readBody(req, (b) => { try { startBot(JSON.parse(b)); res.end('{"ok":true}'); } catch (e) { res.statusCode = 400; res.end(e.message); } });
  }
  if (req.method === 'POST' && u.pathname === '/stop') { stopBot(); say({ t: 'status', running: false }); return res.end('{"ok":true}'); }
  if (req.method === 'POST' && u.pathname === '/cmd') {
    return readBody(req, (b) => { if (bot) { bot.stdin.write(b.trim() + '\n'); res.end('{"ok":true}'); } else { res.statusCode = 409; res.end('{"err":"pas de bot en cours"}'); } });
  }
  res.statusCode = 404; res.end();
}).on('error', (e) => {
  if (e.code === 'EADDRINUSE') { console.log(`launcher déjà en cours -> http://localhost:${PORT} (ouvre juste l'URL)`); process.exit(0); }
  throw e;
}).listen(PORT, () => console.log(`launcher -> http://localhost:${PORT}`));
