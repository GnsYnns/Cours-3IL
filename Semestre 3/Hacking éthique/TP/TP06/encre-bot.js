#!/usr/bin/env node
/**
 * encre-bot.js — client custom pour ENCRE (bot autonome)
 * Zéro dépendance : WebSocket implémenté à la main (RFC6455, client->server masqué).
 *
 * Usage :
 *   node encre-bot.js --create [--name BRUTUS] [--autostart 8] [--style boss]
 *   node encre-bot.js --code ABCD [--name BRUTUS] [--style boss|fair]
 *
 *   --style boss : combos parfaits, techniques secrètes, dodge, ult
 *   --style fair : pareil mais lent, rate des liens (plus humain)
 *   --style unkillable : défense pure (move>contre>dash), attaque sur frames mortes
 *   --style meta : anti-humain (bait, whiff-punish, contre, stunlock, désengage)
 *   --range      : distance à laquelle le bot s'engage (défaut 150)
 *   --map <id>   : (hôte) force la map (gouffre|sanctuaire|cloitre|maree|zen)
 *   --record [f] : enregistre tous les snaps+events en JSONL (défaut rec-<ts>.jsonl)
 *                  -> analyse ensuite avec `node analyse-rec.js <fichier>`
 *   --rejoin [n] : énumère les codes room sur n connexions (défaut 1, max 16)
 *                  séquentiel sans remise : couverture garantie, ~300 codes/s/sonde
 *   --prefix XX  : restreint l'énumération aux codes commençant par XX
 *   --watch [p]  : spectateur local sur http://localhost:p (défaut 8377)
 *
 * À chaud (stdin, sans déco) :
 *   style <boss|meta|meta2|fair|unkillable> · plan <nom|off> · lead <n> · focus <nom|off> · quit
 */
'use strict';
const tls = require('tls');
const fs = require('fs');
const crypto = require('crypto');
const { URL } = require('url');

// ---------- args ----------
const args = {};
for (let i = 2; i < process.argv.length; i++) {
  const a = process.argv[i];
  if (a.startsWith('--')) {
    const k = a.slice(2);
    const nxt = process.argv[i + 1];
    if (nxt && !nxt.startsWith('--')) { args[k] = nxt; i++; } else args[k] = true;
  }
}
const HOST = args.host || 'encre.demodevv.fr';
const NAME = (args.name || 'BRUTUS').slice(0, 40);
let STYLE = args.style || 'boss';
const ENGAGE = +args.range || 150;
const AUTOSTART = args.autostart === true ? 10 : +args.autostart || 0;
let FORCE_PLAN = args.plan || null; // forcer un combo: basic|spinx|danse|jugement|dashin|ult
const DEBUG = !!args.debug;
let LEAD = +(args.lead ?? 6); // ticks d'avance pour compenser latence snap+send
let FOCUS = args.focus || null; // nom d'un joueur à cibler en priorité (focus <nom|off>)
// --record [fichier] : dump JSONL de tout ce que voit le bot (snaps+events) pour analyse
const REC_FD = args.record ? fs.openSync(args.record === true ? `rec-${Date.now()}.jsonl` : String(args.record), 'a') : null;
const rec = (o) => { if (REC_FD != null) try { fs.writeSync(REC_FD, JSON.stringify(o) + '\n'); } catch {} };

// ---------- constantes extraites du bundle client ----------
const T = { LIGHT: 1, HEAVY: 2, DASH: 4, RANGED: 8, ULT: 16 };
const dur = (a) => a.startup + a.active; // _()
const V = {
  l1:      { startup: 5, active: 4,  recovery: 16, damage: 7,  range: 64, halfAngle: 1.25, lunge: 260 },
  l2:      { startup: 5, active: 4,  recovery: 16, damage: 8,  range: 64, halfAngle: 1.25, lunge: 260 },
  l3:      { startup: 10, active: 5, recovery: 24, damage: 15, range: 86, halfAngle: 0.45, lunge: 520 },
  heavy:   { startup: 3, active: 7,  recovery: 30, damage: 12, range: 80, halfAngle: Math.PI, lunge: 0 },
  lunge:   { startup: 6, active: 6,  recovery: 22, damage: 12, range: 70, halfAngle: 0.4,  lunge: 900 },
  spin:    { startup: 4, active: 10, recovery: 18, damage: 9,  range: 95, halfAngle: Math.PI, lunge: 0, pull: 1 },
  exec:    { startup: 9, active: 4,  recovery: 26, damage: 22, range: 80, halfAngle: 0.7,  lunge: 200 },
  flurry:  { startup: 3, active: 20, recovery: 18, damage: 4,  range: 72, halfAngle: 0.6,  lunge: 120 },
  dashStrike:{startup:3, active: 4,  recovery: 18, damage: 11, range: 80, halfAngle: 0.5,  lunge: 600 },
  riposte: { startup: 2, active: 4,  recovery: 20, damage: 14, range: 76, halfAngle: 1.1,  lunge: 180 },
  blink:   { startup: 4, active: 4,  recovery: 18, damage: 10, range: 70, halfAngle: 1.2,  lunge: 0, invuln: 4 },
  danse:   { startup: 4, active: 30, recovery: 22, damage: 5,  range: 92, halfAngle: Math.PI, lunge: 0 },
  jugement:{ startup: 10, active: 6, recovery: 30, damage: 30, range: 135, halfAngle: Math.PI, lunge: 120 },
};
const RANGED = { startup: 6, recovery: 14 };
// S : table des liens — fenêtres [from, until] en ticks depuis le début de prev
const S = {
  l1:        [L('l2', dur(V.l1) + 2, dur(V.l1) + 9), H('lunge', dur(V.l1) + 2, dur(V.l1) + 7)],
  l2:        [L('l3', dur(V.l2) + 2, dur(V.l2) + 9), H('spin', dur(V.l2) + 2, dur(V.l2) + 9), L('flurry', dur(V.l2) + 15, dur(V.l2) + 24)],
  spin:      [L('exec', dur(V.spin) + 3, dur(V.spin) + 12), L('flurry', dur(V.spin) + 18, dur(V.spin) + 27)],
  lunge:     [L('l2', dur(V.lunge) + 2, dur(V.lunge) + 9), H('spin', dur(V.lunge) + 2, dur(V.lunge) + 9)],
  l3:        [H('riposte', dur(V.l3) + 2, dur(V.l3) + 10)],
  flurry:    [H('spin', dur(V.flurry) + 2, dur(V.flurry) + 10)],
  dashStrike:[L('l2', dur(V.dashStrike) + 2, dur(V.dashStrike) + 9), H('lunge', dur(V.dashStrike) + 2, dur(V.dashStrike) + 7)],
  riposte:   [L('exec', dur(V.riposte) + 3, dur(V.riposte) + 12)],
  blink:     [L('l2', dur(V.blink) + 2, dur(V.blink) + 9), H('spin', dur(V.blink) + 2, dur(V.blink) + 9)],
  heavy:     [L('riposte', dur(V.heavy) + 2, dur(V.heavy) + 12)], // cond power>=.5
  dash:      [L('dashStrike', 7, 18)],
  ranged:    [L('blink', RANGED.startup + 3, RANGED.startup + 30)],
};
function L(to, from, until) { return { btn: 'L', bit: T.LIGHT, to, from, until }; }
function H(to, from, until) { return { btn: 'H', bit: T.HEAVY, to, from, until }; }

// ---------- mini client WebSocket ----------
function wsConnect(url) {
  return new Promise((resolve, reject) => {
    const u = new URL(url);
    const key = crypto.randomBytes(16).toString('base64');
    const sock = tls.connect({ host: u.hostname, port: 443, servername: u.hostname }, () => {
      sock.write(
        `GET ${u.pathname} HTTP/1.1\r\nHost: ${u.host}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n` +
        `Sec-WebSocket-Key: ${key}\r\nSec-WebSocket-Version: 13\r\nOrigin: https://${u.hostname}\r\n\r\n`);
    });
    let buf = Buffer.alloc(0), hsDone = false, frags = [];
    const api = {
      send(o) {
        const payload = Buffer.from(typeof o === 'string' ? o : JSON.stringify(o));
        const mask = crypto.randomBytes(4);
        let head;
        if (payload.length < 126) head = Buffer.from([0x81, 0x80 | payload.length]);
        else if (payload.length < 65536) { head = Buffer.alloc(4); head[0] = 0x81; head[1] = 0xfe; head.writeUInt16BE(payload.length, 2); }
        else { head = Buffer.alloc(10); head[0] = 0x81; head[1] = 0xff; head.writeBigUInt64BE(BigInt(payload.length), 2); }
        for (let i = 0; i < payload.length; i++) payload[i] ^= mask[i & 3];
        sock.write(Buffer.concat([head, mask, payload]));
      },
      close() { try { sock.destroy(); } catch {} },
      onmsg: () => {}, onclose: () => {},
    };
    sock.on('data', (d) => {
      buf = Buffer.concat([buf, d]);
      if (!hsDone) {
        const idx = buf.indexOf('\r\n\r\n');
        if (idx < 0) return;
        const head = buf.slice(0, idx).toString();
        buf = buf.slice(idx + 4);
        if (!head.includes('101')) return reject(new Error('handshake: ' + head.split('\r\n')[0]));
        hsDone = true; resolve(api);
      }
      for (;;) {
        if (buf.length < 2) break;
        const fin = buf[0] & 0x80, op = buf[0] & 0x0f;
        let len = buf[1] & 0x7f, off = 2;
        if (len === 126) { if (buf.length < 4) break; len = buf.readUInt16BE(2); off = 4; }
        else if (len === 127) { if (buf.length < 10) break; len = Number(buf.readBigUInt64BE(2)); off = 10; }
        if (buf.length < off + len) break;
        const payload = buf.slice(off, off + len);
        buf = buf.slice(off + len);
        if (op === 9) { // ping -> pong
          const mask = crypto.randomBytes(4);
          const p = Buffer.from(payload); for (let i = 0; i < p.length; i++) p[i] ^= mask[i & 3];
          const h = Buffer.from([0x8a, 0x80 | p.length]);
          sock.write(Buffer.concat([h, mask, p])); continue;
        }
        if (op === 8) { api.onclose(); continue; }
        if (op === 1 || op === 0) { frags.push(payload); if (fin) { api.onmsg(Buffer.concat(frags).toString()); frags = []; } }
      }
    });
    sock.on('error', reject);
    sock.on('close', () => api.onclose());
  });
}

// ---------- bot ----------
const MAPS = {"sanctuaire":{"w":1800,"h":1400,"name":"Sanctuaire","obstacles":[{"x":1246.4101615137756,"y":865,"r":28,"kind":"pillar"},{"x":900,"y":1030,"r":28,"kind":"pillar"},{"x":553.5898384862246,"y":865.0000000000001,"r":28,"kind":"pillar"},{"x":553.5898384862245,"y":535.0000000000001,"r":28,"kind":"pillar"},{"x":899.9999999999999,"y":370,"r":28,"kind":"pillar"},{"x":1246.4101615137756,"y":535.0000000000001,"r":28,"kind":"pillar"},{"x":260,"y":240,"r":36,"kind":"pillar"},{"x":1540,"y":240,"r":36,"kind":"pillar"},{"x":260,"y":1160,"r":36,"kind":"pillar"},{"x":1540,"y":1160,"r":36,"kind":"pillar"},{"x":560,"y":520,"r":26,"kind":"rock"},{"x":1250,"y":470,"r":22,"kind":"rock"},{"x":480,"y":960,"r":30,"kind":"rock"},{"x":1330,"y":930,"r":24,"kind":"rock"},{"x":900,"y":230,"r":20,"kind":"rock"},{"x":900,"y":1180,"r":22,"kind":"rock"},{"x":180,"y":700,"r":24,"kind":"rock"},{"x":1620,"y":700,"r":26,"kind":"rock"}],"ground":null},"gouffre":{"w":2000,"h":1300,"name":"Le Gouffre","obstacles":[{"x":330,"y":520,"r":30,"kind":"pillar"},{"x":380,"y":820,"r":26,"kind":"pillar"},{"x":1670,"y":520,"r":30,"kind":"pillar"},{"x":1620,"y":820,"r":26,"kind":"pillar"},{"x":1000,"y":210,"r":24,"kind":"rock"},{"x":1000,"y":1090,"r":24,"kind":"rock"}],"ground":[{"kind":"circle","x":430,"y":650,"r":330},{"kind":"circle","x":1570,"y":650,"r":330},{"kind":"capsule","x0":700,"y0":650,"x1":1300,"y1":650,"r":62},{"kind":"circle","x":1000,"y":230,"r":150},{"kind":"circle","x":1000,"y":1070,"r":150},{"kind":"capsule","x0":620,"y0":430,"x1":900,"y1":280,"r":40},{"kind":"capsule","x0":1380,"y0":430,"x1":1100,"y1":280,"r":40},{"kind":"capsule","x0":620,"y0":870,"x1":900,"y1":1020,"r":40},{"kind":"capsule","x0":1380,"y0":870,"x1":1100,"y1":1020,"r":40}]},"cloitre":{"w":1400,"h":1400,"name":"Le Clo\u00eetre","obstacles":[{"x":270,"y":270,"r":18,"kind":"pillar"},{"x":270,"y":1130,"r":18,"kind":"pillar"},{"x":377.5,"y":270,"r":18,"kind":"pillar"},{"x":377.5,"y":1130,"r":18,"kind":"pillar"},{"x":270,"y":377.5,"r":18,"kind":"pillar"},{"x":1130,"y":377.5,"r":18,"kind":"pillar"},{"x":485,"y":270,"r":18,"kind":"pillar"},{"x":485,"y":1130,"r":18,"kind":"pillar"},{"x":270,"y":485,"r":18,"kind":"pillar"},{"x":1130,"y":485,"r":18,"kind":"pillar"},{"x":592.5,"y":270,"r":18,"kind":"pillar"},{"x":592.5,"y":1130,"r":18,"kind":"pillar"},{"x":270,"y":592.5,"r":18,"kind":"pillar"},{"x":1130,"y":592.5,"r":18,"kind":"pillar"},{"x":807.5,"y":270,"r":18,"kind":"pillar"},{"x":807.5,"y":1130,"r":18,"kind":"pillar"},{"x":270,"y":807.5,"r":18,"kind":"pillar"},{"x":1130,"y":807.5,"r":18,"kind":"pillar"},{"x":915,"y":270,"r":18,"kind":"pillar"},{"x":915,"y":1130,"r":18,"kind":"pillar"},{"x":270,"y":915,"r":18,"kind":"pillar"},{"x":1130,"y":915,"r":18,"kind":"pillar"},{"x":1022.5,"y":270,"r":18,"kind":"pillar"},{"x":1022.5,"y":1130,"r":18,"kind":"pillar"},{"x":270,"y":1022.5,"r":18,"kind":"pillar"},{"x":1130,"y":1022.5,"r":18,"kind":"pillar"},{"x":1130,"y":270,"r":18,"kind":"pillar"},{"x":1130,"y":1130,"r":18,"kind":"pillar"},{"x":120,"y":120,"r":34,"kind":"pillar"},{"x":1280,"y":120,"r":34,"kind":"pillar"},{"x":120,"y":1280,"r":34,"kind":"pillar"},{"x":1280,"y":1280,"r":34,"kind":"pillar"},{"x":700,"y":700,"r":78,"kind":"basin"}],"ground":null},"maree":{"w":1900,"h":1500,"name":"La Mar\u00e9e","obstacles":[{"x":700,"y":560,"r":28,"kind":"rock"},{"x":1220,"y":520,"r":24,"kind":"rock"},{"x":640,"y":990,"r":26,"kind":"rock"},{"x":1260,"y":960,"r":30,"kind":"rock"},{"x":950,"y":750,"r":34,"kind":"pillar"},{"x":400,"y":380,"r":22,"kind":"rock"},{"x":1500,"y":1120,"r":22,"kind":"rock"}],"ground":null},"zen":{"w":2300,"h":1600,"name":"Jardin zen","obstacles":[{"x":520,"y":420,"r":30,"kind":"rock"},{"x":566,"y":442,"r":16,"kind":"rock"},{"x":1700,"y":380,"r":30,"kind":"rock"},{"x":1746,"y":402,"r":16,"kind":"rock"},{"x":1150,"y":800,"r":30,"kind":"rock"},{"x":1196,"y":822,"r":16,"kind":"rock"},{"x":460,"y":1180,"r":30,"kind":"rock"},{"x":506,"y":1202,"r":16,"kind":"rock"},{"x":1820,"y":1220,"r":30,"kind":"rock"},{"x":1866,"y":1242,"r":16,"kind":"rock"},{"x":1150,"y":260,"r":30,"kind":"rock"},{"x":1196,"y":282,"r":16,"kind":"rock"},{"x":1180,"y":1380,"r":30,"kind":"rock"},{"x":1226,"y":1402,"r":16,"kind":"rock"},{"x":250,"y":800,"r":30,"kind":"pillar"},{"x":2050,"y":800,"r":30,"kind":"pillar"}],"ground":null}};

const st = {
  id: 0, code: null, room: null, phase: 'connecting',
  snap: null, tick: 0, snapAt: 0, seq: 0,
  plan: [], press: null, holdUntil: 0, lastActions: [],
  startSentAt: 0, dodgeUntil: 0, mx: 0, my: 0,
};
const estTick = () => st.tick + (st.snapAt ? (Date.now() - st.snapAt) * 0.06 : 0);
const meP = () => st.snap?.players.find(p => p.id === st.id);
const enemies = () => (st.snap?.players || []).filter(p => p.id !== st.id && p.alive);
const norm = (a) => { while (a > Math.PI) a -= 2 * Math.PI; while (a < -Math.PI) a += 2 * Math.PI; return a; };

function pickPlan(me, foe, dist) {
  if (FORCE_PLAN) return FORCE_PLAN;
  const r = Math.random();
  if (STYLE === 'fair' && r < 0.45) return 'basic';
  if (dist > 320) return r < 0.5 ? 'dashin' : 'walk';
  if (me.ult >= 100 && dist < 170) return 'ult';
  if (r < 0.28) return 'danse';      // secret : lunge>spin>flurry -> DANSE DES LAMES
  if (r < 0.44) return 'jugement';   // secret : riposte*>exec -> JUGEMENT (quasi one-shot)
  if (r < 0.62) return 'spinx';      // l1>l2>spin>exec
  if (r < 0.8)  return 'dashin';
  return 'basic';
}

function planSteps(name) {
  switch (name) {
    case 'basic':    return [{ start: 'L' }, { prev: 'l1', btn: 'L', to: 'l2' }, { prev: 'l2', btn: 'L', to: 'l3' }];
    case 'spinx':    return [{ start: 'L' }, { prev: 'l1', btn: 'L', to: 'l2' }, { prev: 'l2', btn: 'H', to: 'spin' }, { prev: 'spin', btn: 'L', to: 'exec' }];
    case 'danse':    return [{ start: 'L' }, { prev: 'l1', btn: 'H', to: 'lunge' }, { prev: 'lunge', btn: 'H', to: 'spin' }, { prev: 'spin', btn: 'L', to: 'flurry' /* -> danse */ }];
    case 'jugement': return [{ hold: 'H', ticks: 62 }, { prev: 'heavy', btn: 'L', to: 'riposte', perfect: true }, { prev: 'riposte', btn: 'L', to: 'exec' /* -> jugement */ }];
    case 'dashin':   return [{ start: 'D' }, { prev: 'dash', btn: 'L', to: 'dashStrike' }, { prev: 'dashStrike', btn: 'H', to: 'lunge' }, { prev: 'lunge', btn: 'H', to: 'spin' }];
    case 'stunlock': return [{ start: 'L' }, { prev: 'l1', btn: 'L', to: 'l2' }, { prev: 'l2', btn: 'L', to: 'l3' }, { prev: 'l3', btn: 'H', to: 'riposte' }, { prev: 'riposte', btn: 'L', to: 'exec' }];
    case 'punish':   return [{ start: 'L' }, { prev: 'l1', btn: 'H', to: 'lunge' }, { prev: 'lunge', btn: 'H', to: 'spin' }, { prev: 'spin', btn: 'L', to: 'exec' }];
    case 'poke':     return [{ hold: 'R', ticks: 38 }];
    case 'ult':      return [{ bit: T.ULT }];
    default:         return [{ start: 'L' }];
  }
}

// ---------- mode UNKILLABLE ----------
// reach effective : portée + avancée du lunge pendant startup+active (px/tick)
const effReach = (a) => a.range + (a.lunge || 0) * (a.startup + a.active) / 60 + 16;
const WALK = 250 / 60; // px par tick

// menace entrante la plus urgente (coup adverse qui va nous toucher)
function incoming(me, foes) {
  let worst = null;
  for (const f of foes) {
    const a = V[f.action];
    if (!a || !f.alive) continue;
    const d = Math.hypot(f.x - me.x, f.y - me.y);
    const angToMe = Math.atan2(me.y - f.y, me.x - f.x);
    const facing = Math.abs(norm(angToMe - f.dir)) < a.halfAngle + 0.1;
    const reach = effReach(a);
    if (!facing || d > reach + 8) continue; // whiff probable / hors de portée
    const hitFrom = Math.max(0, a.startup - f.at);          // ticks avant début de l'active
    const hitUntil = a.startup + a.active - f.at;           // ticks jusqu'à fin de l'active
    if (hitUntil < 0) continue;                             // coup déjà passé
    const t = { foe: f, a, d, reach, hitFrom, hitUntil, angToMe };
    if (!worst || t.hitFrom < worst.hitFrom) worst = t;
  }
  return worst;
}
// projectile entrant ?
function incomingProj(me) {
  for (const p of st.snap?.projs || []) {
    if (p.owner === st.id) continue;
    const spd = (p.charged ? 900 : 720) / 60;
    const rx = me.x - p.x, ry = me.y - p.y;
    const tCA = (rx * Math.cos(p.dir) + ry * Math.sin(p.dir)) / spd; // ticks avant plus proche passage
    const perp = Math.abs(rx * Math.sin(p.dir) - ry * Math.cos(p.dir));
    if (tCA > 0 && tCA < 20 && perp < 50) return { tCA, dir: p.dir, side: rx * Math.sin(p.dir) - ry * Math.cos(p.dir) > 0 ? -1 : 1 };
  }
  return null;
}
// frames mortes adverses : stagger / fall / whiff / recovery / charge à distance
function vuln(me, foe) {
  if (!foe || !foe.alive) return null;
  if (foe.action === 'stagger' || foe.action === 'fall') return 'free';   // ne peut rien faire (sauf rupture à 30 ult)
  const a = V[foe.action];
  if (a) {
    const d = Math.hypot(foe.x - me.x, foe.y - me.y);
    const facing = Math.abs(norm(Math.atan2(me.y - foe.y, me.x - foe.x) - foe.dir)) < a.halfAngle;
    if (foe.at > a.startup + a.active) return 'recovery';                  // dead frames (dash-cancel possible mais réactable)
    if (!facing || d > effReach(a) + 8) return 'whiff';                    // attaque dans le vide -> recovery gratuite
    return null;
  }
  if (foe.action === 'rangedCharge') return null;                          // peut lâcher le tir à tout moment
  // idle : on n'attaque que dans son dos (pas dans son cône)
  const facing = Math.abs(norm(Math.atan2(me.y - foe.y, me.x - foe.x) - foe.dir)) < 1.0;
  return facing ? null : 'back';
}

// ---------- conscience du terrain : vide (gouffre) & bords de map ----------
function curMap() { return MAPS[st.room?.map] || null; }

function walkable(x, y, margin) {
  const map = curMap();
  if (!map) return true;
  if (!map.ground) return x > margin && y > margin && x < map.w - margin && y < map.h - margin;
  for (const g of map.ground) {
    if (g.kind === 'circle') {
      if (Math.hypot(x - g.x, y - g.y) <= g.r - margin) return true;
    } else { // capsule : distance au segment <= r
      const dx = g.x1 - g.x0, dy = g.y1 - g.y0;
      const t = Math.max(0, Math.min(1, ((x - g.x0) * dx + (y - g.y0) * dy) / (dx * dx + dy * dy || 1)));
      if (Math.hypot(x - (g.x0 + t * dx), y - (g.y0 + t * dy)) <= g.r - margin) return true;
    }
  }
  return false;
}

function safeCenter(x, y) {
  const map = curMap();
  if (!map) return { x, y };
  if (!map.ground) return { x: map.w / 2, y: map.h / 2 };
  let best = null, bd = 1e18;
  for (const g of map.ground) {
    const cx = g.kind === 'circle' ? g.x : (g.x0 + g.x1) / 2;
    const cy = g.kind === 'circle' ? g.y : (g.y0 + g.y1) / 2;
    const d = Math.hypot(cx - x, cy - y);
    if (d < bd) { bd = d; best = { x: cx, y: cy }; }
  }
  return best || { x: map.w / 2, y: map.h / 2 };
}

// projette le mouvement voulu et le redirige s'il sort du sol (marge = rayon + latence)
function steerSafe(f, me) {
  const MARGIN = 24;
  const m = Math.hypot(f.mx || 0, f.my || 0);
  if (m < 1e-4) {
    st.edgeBlock = false;
    if (walkable(me.x, me.y, MARGIN)) return f;
    const c = safeCenter(me.x, me.y);                       // trop près du bord : recentrage
    const a = Math.atan2(c.y - me.y, c.x - me.x);
    return { ...f, mx: Math.cos(a) * 0.8, my: Math.sin(a) * 0.8 };
  }
  const dists = (f.btn & T.DASH) ? [30, 90, 180] : [46];    // un dash traverse ~180px
  const a0 = Math.atan2(f.my, f.mx);
  const ok = (a) => dists.every(d => walkable(me.x + Math.cos(a) * d, me.y + Math.sin(a) * d, MARGIN));
  if (ok(a0)) { st.edgeBlock = false; return f; }
  let a = null;
  for (const off of [0.5, -0.5, 1.0, -1.0, 1.6, -1.6, 2.2, -2.2, Math.PI]) {
    if (ok(a0 + off)) { a = a0 + off; break; }
  }
  if (a === null) { const c = safeCenter(me.x, me.y); a = Math.atan2(c.y - me.y, c.x - me.x); }
  if (!st.edgeBlock) console.log('[edge] mouvement redirigé — bord de map');
  st.edgeBlock = true;
  return { ...f, mx: Math.cos(a) * m, my: Math.sin(a) * m };
}

function decideFrame() {
  const me = meP();
  if (!me || !me.alive) return { mx: 0, my: 0, aim: 0, btn: 0 };
  const foes = enemies();
  const nearest = foes.sort((a, b) => Math.hypot(a.x - me.x, a.y - me.y) - Math.hypot(b.x - me.x, b.y - me.y))[0];
  const foe = FOCUS ? (foes.find(p => p.name === FOCUS) || nearest) : nearest;

  if (STYLE === 'unkillable') return decideUnkillable(me, foes, foe);
  if (STYLE === 'meta') return decideMeta(me, foes, foe);
  if (STYLE === 'meta2') return decideMeta2(me, foes, foe);

  let mx = 0, my = 0, btn = 0;
  const aim = foe ? Math.atan2(foe.y - me.y, foe.x - me.x) : me.aim || 0;
  const dist = foe ? Math.hypot(foe.x - me.x, foe.y - me.y) : 1e9;

  // PARADE (CONTRE) : dash au dernier moment quand le coup adverse va connecter
  // -> i-frames du dash + hit entrant = counterT -> prochain coup perfect (+25%)
  let parryDir = null;
  if (foe && me.dashCd <= 0 && st.dodgeUntil <= 0 && STYLE !== 'fair') {
    const a = V[foe.action];
    if (a && foe.at >= a.startup - 1 && foe.at <= a.startup + 2) {
      const facing = Math.abs(norm(Math.atan2(me.y - foe.y, me.x - foe.x) - foe.dir)) < a.halfAngle + 0.3;
      if (facing && dist < a.range + 30) {
        parryDir = aim + (Math.random() < 0.5 ? 1 : -1) * Math.PI / 2; // dash latéral, reste à portée
        st.dodgeUntil = estTick() + 4;
      }
    }
  }
  // fair : esquive simple en reculant, un peu en avance (moins pixel-perfect)
  if (foe && me.dashCd <= 0 && st.dodgeUntil <= 0 && STYLE === 'fair') {
    const a = V[foe.action];
    if (a && foe.at >= a.startup - 3 && foe.at <= a.startup + a.active) {
      const facing = Math.abs(norm(Math.atan2(me.y - foe.y, me.x - foe.x) - foe.dir)) < a.halfAngle + 0.4;
      if (facing && dist < a.range + 34) { parryDir = aim + Math.PI; st.dodgeUntil = estTick() + 4; }
    }
  }
  // esquive de projectiles : prédiction de trajectoire
  if (st.dodgeUntil <= 0 && me.dashCd <= 0) {
    for (const p of st.snap?.projs || []) {
      if (p.owner === st.id) continue;
      const spd = (p.charged ? 900 : 720) / 60; // px/tick
      const rx = me.x - p.x, ry = me.y - p.y;
      const fx = Math.cos(p.dir), fy = Math.sin(p.dir);
      const tCA = rx * fx + ry * fy;              // distance le long du tir
      const perp = Math.abs(rx * fy - ry * fx);   // distance latérale au tir
      if (tCA > 0 && tCA < 14 * spd && perp < 55) {
        parryDir = p.dir + (rx * fy - ry * fx > 0 ? -1 : 1) * Math.PI / 2;
        st.dodgeUntil = estTick() + 4;
        break;
      }
    }
  }
  const dodging = st.dodgeUntil > estTick();
  // punition après CONTRE réussi
  if (me.counterT > 0 && me.action === 'idle' && !st.press) {
    st.press = { bit: T.LIGHT, until: estTick() + 2 };
    st.plan = planSteps('spinx'); st.plan.shift(); // enchaîne direct sur l2
  }

  // presse programmée en cours ?
  if (st.press) {
    if (estTick() < st.press.until) btn = st.press.bit;
    else st.press = null;
  }

  if (foe) {
    const wantDist = me.action === 'rangedCharge' ? 420 : 58;
    if (!dodging && ['idle', 'heavyCharge', 'rangedCharge', 'stagger'].includes(me.action)) {
      if (dist > wantDist) { mx = Math.cos(aim); my = Math.sin(aim); }
      else if (dist < 34) { mx = -Math.cos(aim) * 0.6; my = -Math.sin(aim) * 0.6; }
    } else if (dodging) { mx = Math.cos(parryDir ?? aim + Math.PI); my = Math.sin(parryDir ?? aim + Math.PI); btn = T.DASH; }
  }

  // moteur de plan — timing basé sur me.prevT du dernier snap (le serveur
  // applique l'input ~1-2 ticks plus tard : viser from-1 tombe dans la fenêtre
  // ou en pend ; jamais < from-3 = pas de fumble/chainLock)
  if (!st.press && !dodging) {
    if (me.chainLock && me.action === me.prev) {
      // fumble : on laisse l'action finir sans rien presser
    } else {
      if (st.plan.length === 0 && foe) {
        if ((me.action === 'idle' && !me.prev) || (me.prev && !S[me.prev]) || me.chainLock) {
          st.plan = planSteps(pickPlan(me, foe, dist)); st.grace = 0;
        }
      }
      const step = st.plan[0];
      if (step) {
        if (step.bit) { st.press = { bit: step.bit, until: estTick() + 2 }; st.plan.shift(); }
        else if (step.start) {
          const want = step.start === 'L' ? 'l1' : 'dash';
          if (me.prev === want || me.action === want) { st.plan.shift(); } // parti
          else if ((dist < ENGAGE + V.l1.lunge || step.start === 'D') && ['idle', 'dash'].includes(me.action)) {
            if (estTick() >= (st.nextPress || 0)) {
              st.press = { bit: step.start === 'L' ? T.LIGHT : T.DASH, until: estTick() + 2 };
              st.nextPress = estTick() + 12; // re-presse tant que ça n'a pas pris
            }
          } else if (['idle', 'dash'].includes(me.action)) st.plan = []; // trop loin : approche
        } else if (step.hold) {
          const bit = step.hold === 'R' ? T.RANGED : T.HEAVY;
          const chargeAct = step.hold === 'R' ? 'rangedCharge' : 'heavyCharge';
          const fireAct = step.hold === 'R' ? 'ranged' : 'heavy';
          if (me.action === 'idle' || me.action === chargeAct) {
            if (me.action === chargeAct && me.at >= step.ticks) st.plan.shift(); // release
            else btn |= bit;
          } else if (me.action === fireAct) st.plan.shift(); // déjà relâché
          else st.plan = [];
        } else if (step.prev) {
          if (me.prev === step.to || me.action === step.to) { if (DEBUG) console.log(`[plan] ${step.btn}->${step.to} OK (prev=${me.prev}@${me.prevT})`); st.plan.shift(); st.grace = 0; }
          else if (me.prev !== step.prev || me.chainLock) {
            // le snap peut être en retard sur le start : tolérer ~25 ticks avant d'avorter
            if ((st.grace = (st.grace || 0) + 1) > 25) { if (DEBUG) console.log(`[plan] abort: attend ${step.prev}, prev=${me.prev} lock=${me.chainLock}`); st.plan = []; st.grace = 0; }
          }
          else {
            const link = S[step.prev].find(l => l.btn === step.btn && l.to === step.to);
            if (!link) { st.plan = []; }
            else if (me.pend === step.to) { if (DEBUG) console.log(`[plan] ${step.to} en pend`); st.plan.shift(); }
            else if (STYLE === 'fair' && Math.random() < 0.2) { st.plan = []; }
            else if (me.prevT >= link.from - LEAD && me.prevT <= link.until - 4) {
              if (DEBUG) console.log(`[plan] press ${step.btn} pour ${step.to} @prevT=${me.prevT} (fenêtre ${link.from}-${link.until}, lead ${LEAD})`);
              st.press = { bit: link.bit, until: estTick() + 2 };
              st.plan.shift();
            } else if (me.prevT > link.until - 4) { if (DEBUG) console.log(`[plan] fenêtre ratée ${step.prev}->${step.to} prevT=${me.prevT} until=${link.until}`); st.plan = []; }
          }
        }
      }
    }
  }
  // ult opportuniste hors plan
  if (!st.press && me.ult >= 100 && foe && dist < 150 && me.action === 'idle') {
    st.press = { bit: T.ULT, until: estTick() + 2 };
  }
  return { mx, my, aim, btn };
}

// ---------- decideUnkillable ----------
// Priorité : 1) esquive au mouvement  2) CONTRE (dash i-frames -> parry)  3) dash d'évasion
// Attaque : uniquement sur frames mortes adverses (stagger/fall/whiff/recovery/dos)
function decideUnkillable(me, foes, foe) {
  let mx = 0, my = 0, btn = 0;
  const aim = foe ? Math.atan2(foe.y - me.y, foe.x - me.x) : (me.aim || 0);
  const dist = foe ? Math.hypot(foe.x - me.x, foe.y - me.y) : 1e9;

  // presse programmée en cours ?
  if (st.press) {
    if (estTick() < st.press.until) btn = st.press.bit;
    else st.press = null;
  }

  // RUPTURE : staggered + ult>=30 + danger imminent -> dash sort du stun
  const th = incoming(me, foes);
  if (me.action === 'stagger') {
    if (me.ult >= 30 && th && th.hitFrom <= 4 && me.dashCd <= 0) {
      return { mx: Math.cos(th.angToMe + Math.PI), my: Math.sin(th.angToMe + Math.PI), aim, btn: T.DASH };
    }
    return { mx, my, aim, btn }; // staggered : rien d'autre à faire
  }
  if (me.action === 'fall' || !me.alive) return { mx, my, aim, btn };

  // --- DÉFENSE ---
  // projectile ?
  const pr = incomingProj(me);
  let evadeDir = null;
  if (pr) {
    // marche suffit-elle à sortir de la ligne de tir ? (décalage latéral nécessaire)
    const need = (50 - Math.abs(0)); // sortir du couloir ~50px
    if (pr.tCA * WALK > need) evadeDir = pr.dir + pr.side * Math.PI / 2;       // priorité 1 : marcher
    else if (me.dashCd <= 0) { evadeDir = pr.dir + pr.side * Math.PI / 2; btn |= T.DASH; } // priorité 3 : dash
    else evadeDir = pr.dir + pr.side * Math.PI / 2;
  }
  // coup de mêlée entrant ?
  if (th && !btn) {
    const escapeTime = Math.max(0, (th.reach + 8 - th.d) / WALK); // ticks pour sortir de portée
    const side = Math.sign(norm(th.angToMe - th.foe.dir)) || 1;
    if (escapeTime < th.hitFrom) {
      // priorité 1 : le mouvement seul suffit -> on sort latéralement du cône
      evadeDir = th.foe.dir + side * Math.PI / 2;
    } else if (me.dashCd <= 0) {
      // le dash couvre ~10 ticks ; i-frames au début -> CONTRE si le hit tombe dedans
      if (th.hitFrom <= 6) { // priorité 2 : parade frame-perfect (CONTRE)
        evadeDir = th.foe.dir + side * Math.PI / 2;
        btn |= T.DASH;
        st.parryTry = estTick() + 30;
      } else { // priorité 3 : dash d'évasion hors de portée
        evadeDir = th.angToMe + Math.PI;
        btn |= T.DASH;
      }
    } else evadeDir = th.foe.dir + side * Math.PI / 2; // pas de dash : kite latéral
  }
  if (evadeDir !== null) { mx = Math.cos(evadeDir); my = Math.sin(evadeDir); }

  // --- SPACING quand l'adversaire est idle/dangereux : tenir la distance juste hors de sa portée ---
  if (!evadeDir && foe && !vuln(me, foe)) {
    const safe = effReach(V.l3); // pire menace commune
    if (dist < safe) { mx = -Math.cos(aim); my = -Math.sin(aim); }        // trop près : on recule
    else if (dist < safe + 60) {                                          // bande de ring : strafe
      const s = (st.strafeDir ??= Math.random() < 0.5 ? 1 : -1);
      if (Math.random() < 0.02) st.strafeDir = -s;
      mx = -Math.sin(aim) * st.strafeDir * 0.9 - Math.cos(aim) * 0.2;
      my = Math.cos(aim) * st.strafeDir * 0.9 - Math.sin(aim) * 0.2;
    } else { mx = Math.cos(aim) * 0.7; my = Math.sin(aim) * 0.7; }        // loin : on se rapproche doucement
  }

  // --- ATTAQUE : seulement sur frames mortes ---
  const v = foe ? vuln(me, foe) : null;
  if (foe && v && !evadeDir) {
    // ult gratuit sur ennemi stun
    if (me.ult >= 100 && v === 'free' && dist < 140 && me.action === 'idle' && !st.press) {
      st.press = { bit: T.ULT, until: estTick() + 2 };
    }
    // moteur de plan : stunlock prioritaire (l1>l2>l3>riposte>exec = ~150 ticks de stun cumulé)
    if (st.plan.length === 0 && ['idle'].includes(me.action)) {
      st.plan = planSteps(FORCE_PLAN || (v === 'free' ? 'stunlock' : 'basic'));
      st.grace = 0;
    }
  }
  // exécution du plan (même logique que le mode boss, start non gaté par la distance si vulnérable)
  if (!st.press) {
    const step = st.plan[0];
    if (step) {
      if (step.bit) { st.press = { bit: step.bit, until: estTick() + 2 }; st.plan.shift(); }
      else if (step.start) {
        const want = step.start === 'L' ? 'l1' : 'dash';
        if (me.prev === want || me.action === want) st.plan.shift();
        else if (['idle', 'dash'].includes(me.action) && v) {
          if (estTick() >= (st.nextPress || 0)) {
            st.press = { bit: step.start === 'L' ? T.LIGHT : T.DASH, until: estTick() + 2 };
            st.nextPress = estTick() + 12;
          }
        } else st.plan = [];
      } else if (step.hold) {
        const bit = step.hold === 'R' ? T.RANGED : T.HEAVY;
        const chargeAct = step.hold === 'R' ? 'rangedCharge' : 'heavyCharge';
        const fireAct = step.hold === 'R' ? 'ranged' : 'heavy';
        if (me.action === 'idle' || me.action === chargeAct) {
          if (me.action === chargeAct && me.at >= step.ticks) st.plan.shift();
          else btn |= bit;
        } else if (me.action === fireAct) st.plan.shift();
        else st.plan = [];
      } else if (step.prev) {
        if (me.prev === step.to || me.action === step.to) { st.plan.shift(); st.grace = 0; }
        else if (me.prev !== step.prev || me.chainLock) {
          if ((st.grace = (st.grace || 0) + 1) > 25) { st.plan = []; st.grace = 0; }
        } else {
          const link = S[step.prev].find(l => l.btn === step.btn && l.to === step.to);
          if (!link) st.plan = [];
          else if (me.pend === step.to) st.plan.shift();
          else if (me.prevT >= link.from - LEAD && me.prevT <= link.until - 4) {
            if (DEBUG) console.log(`[plan] press ${step.btn} pour ${step.to} @prevT=${me.prevT}`);
            st.press = { bit: link.bit, until: estTick() + 2 };
            st.plan.shift();
          } else if (me.prevT > link.until - 4) st.plan = [];
        }
      }
    }
  }
  // approche de la proie vulnérable
  if (!evadeDir && v && foe && dist > 56) { mx = Math.cos(aim); my = Math.sin(aim); }

  // punition après CONTRE réussi : coup parfait gratuit
  if (me.counterT > 0 && me.action === 'idle' && !st.press) {
    st.press = { bit: T.LIGHT, until: estTick() + 2 };
    st.plan = planSteps('stunlock'); st.plan.shift();
  }
  return { mx, my, aim, btn };
}

// ---------- decideMeta : anti-humain ----------
// Neutre : danse à la lisière de leur portée max (bait). Leur whiff = notre ouverture.
// Dash réservé à la défense (CONTRE/évasion/rupture), jamais à l'approche.
// Confirm -> stunlock. Fin de combo -> désengagement (respect du wake-up).
function decideMeta(me, foes, foe) {
  let mx = 0, my = 0, btn = 0;
  const aim = foe ? Math.atan2(foe.y - me.y, foe.x - me.x) : (me.aim || 0);
  const dist = foe ? Math.hypot(foe.x - me.x, foe.y - me.y) : 1e9;

  if (st.press) {
    if (estTick() < st.press.until) btn = st.press.bit;
    else st.press = null;
  }

  // RUPTURE : staggered + ult>=30 + coup entrant imminent -> dash
  const th = incoming(me, foes);
  if (me.action === 'stagger') {
    if (me.ult >= 30 && th && th.hitFrom <= 4 && me.dashCd <= 0) {
      return { mx: Math.cos(th.angToMe + Math.PI), my: Math.sin(th.angToMe + Math.PI), aim, btn: T.DASH };
    }
    return { mx, my, aim, btn };
  }
  if (me.action === 'fall' || !me.alive) return { mx, my, aim, btn };

  // --- DÉFENSE ---
  const pr = incomingProj(me);
  let evadeDir = null;
  if (pr) {
    evadeDir = pr.dir + pr.side * Math.PI / 2;
    if (pr.tCA * WALK <= 50 && me.dashCd <= 0) btn |= T.DASH; // trop tard pour marcher -> dash
  }
  if (th && !btn) {
    const escapeTime = Math.max(0, (th.reach + 8 - th.d) / WALK);
    const side = Math.sign(norm(th.angToMe - th.foe.dir)) || 1;
    if (escapeTime < th.hitFrom) evadeDir = th.foe.dir + side * Math.PI / 2;      // priorité 1 : marche
    else if (me.dashCd <= 0) {
      evadeDir = th.hitFrom <= 6 ? th.foe.dir + side * Math.PI / 2               // priorité 2 : CONTRE
                               : th.angToMe + Math.PI;                           // priorité 3 : évasion
      btn |= T.DASH;
    } else evadeDir = th.foe.dir + side * Math.PI / 2;
  }
  if (evadeDir !== null) { mx = Math.cos(evadeDir); my = Math.sin(evadeDir); }

  const v = foe ? vuln(me, foe) : null;

  // wake-up respect : leur stun finit et on n'a plus de combo -> on sort
  if (foe && foe.action === 'stagger' && foe.at >= foe.staggerT - 3 && st.plan.length === 0 && ['exec', 'jugement', 'danse', 'riposte'].includes(me.prev || '')) {
    st.retreatUntil = estTick() + 20;
  }
  if (st.retreatUntil && estTick() < st.retreatUntil && foe) {
    return { mx: -Math.cos(aim), my: -Math.sin(aim), aim, btn };
  }

  // --- PUNISH : frames mortes adverses ---
  if (foe && v && !evadeDir) {
    if (me.ult >= 100 && v === 'free' && dist < 140 && me.action === 'idle' && !st.press) {
      st.press = { bit: T.ULT, until: estTick() + 2 };
    }
    if (st.plan.length === 0 && me.action === 'idle') {
      let plan = 'punish';
      if (v === 'free' || v === 'back' || dist < 140) {
        const r = Math.random(); // rotation anti-lecture : stunlock majoritaire mais pas systématique
        plan = r < 0.5 ? 'stunlock' : r < 0.75 ? 'spinx' : r < 0.9 ? 'punish' : 'basic';
      }
      st.plan = planSteps(FORCE_PLAN || plan);
      st.grace = 0;
    }
    if (dist > 50 && !st.press) { mx = Math.cos(aim); my = Math.sin(aim); }
  }

  // --- NEUTRE : bait à la lisière de leur portée ---
  if (foe && !v && !evadeDir && me.action === 'idle') {
    const theirReach = effReach(V.lunge); // ~266px = leur meilleure ouverture
    st.feint ??= { dir: 1, until: 0 };
    if (estTick() > st.feint.until) { st.feint.dir = -st.feint.dir; st.feint.until = estTick() + 16 + Math.random() * 30; }
    const band = theirReach - 25 + st.feint.dir * 35; // feintes in/out de [reach-60, reach+10]
    if (dist > band + 25) {
      // approche en spirale vers leur dos
      const behind = Math.sign(norm(aim - (foe.dir + Math.PI))) || 1;
      mx = Math.cos(aim) * 0.75 - Math.sin(aim) * behind * 0.55;
      my = Math.sin(aim) * 0.75 + Math.cos(aim) * behind * 0.55;
    } else if (dist < band - 25) {
      mx = -Math.cos(aim); my = -Math.sin(aim); // trop près : on sort
    } else {
      const s = st.strafeDir ??= (Math.random() < 0.5 ? 1 : -1);
      if (Math.random() < 0.015) st.strafeDir = -s;
      mx = -Math.sin(aim) * s + Math.cos(aim) * st.feint.dir * 0.45;
      my = Math.cos(aim) * s + Math.sin(aim) * st.feint.dir * 0.45;
    }
    // anti-turtle : s'ils fuient longtemps -> tir chargé pour forcer la réaction
    st.farT = dist > 380 ? (st.farT || 0) + 1 : 0;
    if (st.farT > 90 && me.rangedCd === 0 && st.plan.length === 0) { st.plan = planSteps('poke'); }
  }

  // --- exécution du plan ---
  if (!st.press) {
    const step = st.plan[0];
    if (step) {
      if (step.bit) { st.press = { bit: step.bit, until: estTick() + 2 }; st.plan.shift(); }
      else if (step.start) {
        const want = step.start === 'L' ? 'l1' : 'dash';
        if (me.prev === want || me.action === want) st.plan.shift();
        else if (v && ['idle', 'dash'].includes(me.action) && dist < effReach(V.lunge) + 30) {
          if (estTick() >= (st.nextPress || 0)) {
            st.press = { bit: step.start === 'L' ? T.LIGHT : T.DASH, until: estTick() + 2 };
            st.nextPress = estTick() + 12;
          }
        } else if (['idle', 'dash'].includes(me.action)) st.plan = [];
      } else if (step.hold) {
        const bit = step.hold === 'R' ? T.RANGED : T.HEAVY;
        const chargeAct = step.hold === 'R' ? 'rangedCharge' : 'heavyCharge';
        const fireAct = step.hold === 'R' ? 'ranged' : 'heavy';
        if (me.action === 'idle' || me.action === chargeAct) {
          if (me.action === chargeAct && me.at >= step.ticks) st.plan.shift();
          else btn |= bit;
        } else if (me.action === fireAct) st.plan.shift();
        else st.plan = [];
      } else if (step.prev) {
        if (me.prev === step.to || me.action === step.to) { st.plan.shift(); st.grace = 0; }
        else if (me.prev !== step.prev || me.chainLock) {
          if ((st.grace = (st.grace || 0) + 1) > 25) { st.plan = []; st.grace = 0; }
        } else {
          const link = S[step.prev].find(l => l.btn === step.btn && l.to === step.to);
          if (!link) st.plan = [];
          else if (me.pend === step.to) st.plan.shift();
          else if (me.prevT >= link.from - LEAD && me.prevT <= link.until - 4) {
            if (DEBUG) console.log(`[plan] press ${step.btn} pour ${step.to} @prevT=${me.prevT}`);
            st.press = { bit: link.bit, until: estTick() + 2 };
            st.plan.shift();
          } else if (me.prevT > link.until - 4) st.plan = [];
        }
      }
      // plan fini après un finisher -> retraite
      if (st.plan.length === 0 && ['exec', 'jugement', 'danse', 'riposte'].includes(me.prev || '')) {
        st.retreatUntil = estTick() + 20;
      }
    }
  }

  // punition après CONTRE réussi
  if (me.counterT > 0 && me.action === 'idle' && !st.press) {
    st.press = { bit: T.LIGHT, until: estTick() + 2 };
    st.plan = planSteps('stunlock'); st.plan.shift();
  }
  return { mx, my, aim, btn };
}

// ---------- decideMeta2 : anti-humain v2 (data-driven) ----------
// Appris sur session.jsonl : les bons humains esquivent nos engages SUR LECTURE
// (~370ms) puis nous punissent en recovery, et les zoneurs campent à ~280px.
// Différences vs meta : engage seulement quand leur dash est en cd (dodgeless),
// feinte pour provoquer leur dash, chasse active au rangedCharge, orbite sous
// la portée de tir confortable, opener discipliné par distance.
const ATK_ACTS = new Set(['l1','l2','l3','lunge','spin','dashStrike','exec','riposte','heavy','ranged','flurry','ult','danse','jugement','dash']);
function trackFoe(foe) {
  const f = (st.track ??= {})[foe.id] ??= { seq: [], last: '' };
  if (foe.action !== f.last) { f.seq.push(foe.action); f.last = foe.action; if (f.seq.length > 240) f.seq.shift(); }
}
const foeStyle = (foe) => {
  const f = st.track?.[foe.id];
  if (!f || f.seq.length < 8) return { ranged: 0 };
  const atks = f.seq.filter(a => ATK_ACTS.has(a));
  return { ranged: atks.length ? atks.filter(a => a === 'ranged' || a === 'rangedCharge').length / atks.length : 0 };
};

function decideMeta2(me, foes, foe) {
  let mx = 0, my = 0, btn = 0;
  const aim = foe ? Math.atan2(foe.y - me.y, foe.x - me.x) : (me.aim || 0);
  const dist = foe ? Math.hypot(foe.x - me.x, foe.y - me.y) : 1e9;
  if (foe) trackFoe(foe);
  const zoner = foe && foeStyle(foe).ranged > 0.4;

  if (st.press) {
    if (estTick() < st.press.until) btn = st.press.bit;
    else st.press = null;
  }

  // RUPTURE : staggered + ult>=30 + coup entrant imminent -> dash
  const th = incoming(me, foes);
  if (me.action === 'stagger') {
    if (me.ult >= 30 && th && th.hitFrom <= 4 && me.dashCd <= 0) {
      return { mx: Math.cos(th.angToMe + Math.PI), my: Math.sin(th.angToMe + Math.PI), aim, btn: T.DASH };
    }
    return { mx, my, aim, btn };
  }
  if (me.action === 'fall' || !me.alive) return { mx, my, aim, btn };

  // --- DÉFENSE (même triptyque : marche > CONTRE > dash) ---
  const pr = incomingProj(me);
  let evadeDir = null;
  if (pr) {
    evadeDir = pr.dir + pr.side * Math.PI / 2;
    if (pr.tCA * WALK <= 50 && me.dashCd <= 0) btn |= T.DASH;
  }
  if (th && !btn) {
    const escapeTime = Math.max(0, (th.reach + 8 - th.d) / WALK);
    const side = Math.sign(norm(th.angToMe - th.foe.dir)) || 1;
    if (escapeTime < th.hitFrom) evadeDir = th.foe.dir + side * Math.PI / 2;
    else if (me.dashCd <= 0) {
      evadeDir = th.hitFrom <= 6 ? th.foe.dir + side * Math.PI / 2 : th.angToMe + Math.PI;
      btn |= T.DASH;
    } else evadeDir = th.foe.dir + side * Math.PI / 2;
  }
  if (evadeDir !== null) { mx = Math.cos(evadeDir); my = Math.sin(evadeDir); }

  const v = foe ? vuln(me, foe) : null;
  // v2 : leur dash est en cd -> pas d'échappatoire -> engage même de face
  const dodgeless = foe && foe.dashCd > 10 && !['stagger', 'fall'].includes(foe.action);
  // v2 : leur charge de tir = frames mortes tant qu'on est assez près pour interrompre
  const charging = foe && foe.action === 'rangedCharge' && dist < 190;

  // wake-up respect (inchangé)
  if (foe && foe.action === 'stagger' && foe.at >= foe.staggerT - 3 && st.plan.length === 0 && ['exec', 'jugement', 'danse', 'riposte'].includes(me.prev || '')) {
    st.retreatUntil = estTick() + 20;
  }
  if (st.retreatUntil && estTick() < st.retreatUntil && foe) {
    return { mx: -Math.cos(aim), my: -Math.sin(aim), aim, btn };
  }

  // --- PUNISH : frames mortes, dodgeless, ou charge de tir interrompable ---
  const opening = v || dodgeless || charging;
  if (foe && opening && !evadeDir) {
    if (me.ult >= 100 && v === 'free' && dist < 140 && me.action === 'idle' && !st.press) {
      st.press = { bit: T.ULT, until: estTick() + 2 };
    }
    if (st.plan.length === 0 && me.action === 'idle' && dist < 240) {
      let plan;
      if (v === 'free' || v === 'back' || dist < 140) {
        const r = Math.random();
        plan = r < 0.5 ? 'stunlock' : r < 0.75 ? 'spinx' : r < 0.9 ? 'punish' : 'basic';
      } else plan = 'punish';
      st.plan = planSteps(FORCE_PLAN || plan);
      st.grace = 0;
    }
    if (dist > 50 && !st.press) { mx = Math.cos(aim); my = Math.sin(aim); }
  }

  // --- NEUTRE ---
  if (foe && !opening && !evadeDir && me.action === 'idle') {
    if (zoner) {
      // anti-zoner : orbite permanente à ~110px (sous leur portée de tir confortable ~276px)
      const s = st.strafeDir ??= (Math.random() < 0.5 ? 1 : -1);
      if (Math.random() < 0.04) st.strafeDir = -s;
      if (dist > 150) { mx = Math.cos(aim) * 0.8 - Math.sin(aim) * s * 0.5; my = Math.sin(aim) * 0.8 + Math.cos(aim) * s * 0.5; }
      else if (dist < 80) { mx = -Math.cos(aim) * 0.6 - Math.sin(aim) * s * 0.8; my = -Math.sin(aim) * 0.6 + Math.cos(aim) * s * 0.8; }
      else { mx = -Math.sin(aim) * s; my = Math.cos(aim) * s; }
    } else {
      // feinte anti-lecture : ils ont leur dash et on est proche -> avancer SANS attaquer
      // les fait esquiver sur lecture (mesuré ~370ms) -> dash parti -> dodgeless -> engage
      if (foe.dashCd <= 0 && dist < 170 && !st.baiting) st.baiting = estTick() + 20 + Math.random() * 15;
      if (st.baiting && estTick() < st.baiting) {
        mx = Math.cos(aim) * 0.9; my = Math.sin(aim) * 0.9;
      } else {
        st.baiting = 0;
        const theirReach = effReach(V.lunge);
        st.feint ??= { dir: 1, until: 0 };
        if (estTick() > st.feint.until) { st.feint.dir = -st.feint.dir; st.feint.until = estTick() + 14 + Math.random() * 28; }
        const band = theirReach - 40 + st.feint.dir * 30; // bande resserrée ~[reach-70, reach-10]
        if (dist > band + 25) {
          const behind = Math.sign(norm(aim - (foe.dir + Math.PI))) || 1;
          mx = Math.cos(aim) * 0.8 - Math.sin(aim) * behind * 0.5;
          my = Math.sin(aim) * 0.8 + Math.cos(aim) * behind * 0.5;
        } else if (dist < band - 25) {
          mx = -Math.cos(aim); my = -Math.sin(aim);
        } else {
          const s = st.strafeDir ??= (Math.random() < 0.5 ? 1 : -1);
          if (Math.random() < 0.02) st.strafeDir = -s;
          mx = -Math.sin(aim) * s + Math.cos(aim) * st.feint.dir * 0.4;
          my = Math.cos(aim) * s + Math.sin(aim) * st.feint.dir * 0.4;
        }
      }
      st.farT = dist > 380 ? (st.farT || 0) + 1 : 0;
      if (st.farT > 90 && me.rangedCd === 0 && st.plan.length === 0) st.plan = planSteps('poke');
    }
  }

  // --- exécution du plan (start autorisé aussi sur dodgeless/charging) ---
  if (!st.press) {
    const step = st.plan[0];
    if (step) {
      if (step.bit) { st.press = { bit: step.bit, until: estTick() + 2 }; st.plan.shift(); }
      else if (step.start) {
        const want = step.start === 'L' ? 'l1' : 'dash';
        if (me.prev === want || me.action === want) st.plan.shift();
        else if (opening && ['idle', 'dash'].includes(me.action) && dist < effReach(V.lunge) + 30) {
          if (estTick() >= (st.nextPress || 0)) {
            st.press = { bit: step.start === 'L' ? T.LIGHT : T.DASH, until: estTick() + 2 };
            st.nextPress = estTick() + 12;
          }
        } else if (['idle', 'dash'].includes(me.action)) st.plan = [];
      } else if (step.hold) {
        const bit = step.hold === 'R' ? T.RANGED : T.HEAVY;
        const chargeAct = step.hold === 'R' ? 'rangedCharge' : 'heavyCharge';
        const fireAct = step.hold === 'R' ? 'ranged' : 'heavy';
        if (me.action === 'idle' || me.action === chargeAct) {
          if (me.action === chargeAct && me.at >= step.ticks) st.plan.shift();
          else btn |= bit;
        } else if (me.action === fireAct) st.plan.shift();
        else st.plan = [];
      } else if (step.prev) {
        if (me.prev === step.to || me.action === step.to) { st.plan.shift(); st.grace = 0; }
        else if (me.prev !== step.prev || me.chainLock) {
          if ((st.grace = (st.grace || 0) + 1) > 25) { st.plan = []; st.grace = 0; }
        } else {
          const link = S[step.prev].find(l => l.btn === step.btn && l.to === step.to);
          if (!link) st.plan = [];
          else if (me.pend === step.to) st.plan.shift();
          else if (me.prevT >= link.from - LEAD && me.prevT <= link.until - 4) {
            if (DEBUG) console.log(`[plan] press ${step.btn} pour ${step.to} @prevT=${me.prevT}`);
            st.press = { bit: link.bit, until: estTick() + 2 };
            st.plan.shift();
          } else if (me.prevT > link.until - 4) st.plan = [];
        }
      }
      if (st.plan.length === 0 && ['exec', 'jugement', 'danse', 'riposte'].includes(me.prev || '')) {
        st.retreatUntil = estTick() + 20;
      }
    }
  }

  if (me.counterT > 0 && me.action === 'idle' && !st.press) {
    st.press = { bit: T.LIGHT, until: estTick() + 2 };
    st.plan = planSteps('stunlock'); st.plan.shift();
  }
  return { mx, my, aim, btn };
}

// ---------- spectateur local : --watch [port] ----------
const PALETTES = ['#ff3b1f', '#3a2fff', '#ff2d95', '#ffcf3f', '#7a5cff'];
const VIEW_HTML = `<!doctype html><meta charset="utf-8"><title>encre · spectateur</title>
<style>body{background:#0e0e0e;margin:0;overflow:hidden}canvas{display:block;width:100vw;height:100vh}
#feed{position:fixed;left:12px;bottom:10px;color:#999;font:12px monospace;white-space:pre}
#hud{position:fixed;left:12px;top:10px;color:#ccc;font:16px monospace}#hud b{font-size:24px;letter-spacing:4px;color:#fff}
#hud small{display:block;color:#777;font-size:12px}</style>
<canvas id="c"></canvas><div id="hud">room <b id="rc">…</b><small id="st"></small></div><div id="feed"></div>
<script>
const cv=document.getElementById('c'),g=cv.getContext('2d'),feed=document.getElementById('feed');
const MAPS=__MAPS__;
let snap=null,room=null,evs=[];
const P=['#ff3b1f','#3a2fff','#ff2d95','#ffcf3f','#7a5cff'];
function fit(){cv.width=innerWidth;cv.height=innerHeight}addEventListener('resize',fit);fit();
const es=new EventSource('/stream');
es.onmessage=e=>{const m=JSON.parse(e.data);snap=m.snap;room=m.room;
  if(m.code){document.getElementById('rc').textContent=m.code;document.title='encre · '+m.code;}
  if(room){document.getElementById('st').textContent=(room.phase||'')+(room.map?' · '+room.map:'');}
  if(m.evs.length){evs.push(...m.evs.map(x=>x.t));evs=evs.slice(-7);feed.textContent=evs.join('\\n');}};
function draw(){
  g.fillStyle='#0e0e0e';g.fillRect(0,0,cv.width,cv.height);
  const map=MAPS[room?.map]||{w:1800,h:1400,obstacles:[]};
  const s=Math.min(cv.width/map.w,cv.height/map.h)*0.92;
  const ox=(cv.width-map.w*s)/2,oy=(cv.height-map.h*s)/2;
  g.strokeStyle='#333';g.strokeRect(ox,oy,map.w*s,map.h*s);
  // sols du gouffre (zones marchables — tout le reste = vide)
  if(map.ground){g.fillStyle='#141414';for(const gr of map.ground){g.beginPath();
    if(gr.kind==='circle')g.arc(ox+gr.x*s,oy+gr.y*s,gr.r*s,0,7);
    else{const a=Math.atan2(gr.y1-gr.y0,gr.x1-gr.x0),r=gr.r*s;
      g.arc(ox+gr.x0*s,oy+gr.y0*s,r,a+Math.PI/2,a-Math.PI/2);g.arc(ox+gr.x1*s,oy+gr.y1*s,r,a-Math.PI/2,a+Math.PI/2);g.closePath();}
    g.fill();}}
  // obstacles
  g.fillStyle='#1e1e24';for(const o of map.obstacles){g.beginPath();g.arc(ox+o.x*s,oy+o.y*s,o.r*s,0,7);g.fill();
    g.strokeStyle='#2e2e38';g.stroke();}
  // projectiles
  if(snap)for(const p of snap.projs||[]){g.fillStyle=p.charged?'#ffd36a':'#889';g.beginPath();
    g.arc(ox+p.x*s,oy+p.y*s,(p.charged?7:4)*s*1.4,0,7);g.fill();}
  // joueurs
  for(const p of snap?.players||[]){
    const x=ox+p.x*s,y=oy+p.y*s,col=p.dev?'#fff':P[p.style%P.length];
    g.globalAlpha=p.alive?1:.3;
    g.fillStyle=col;g.beginPath();g.arc(x,y,14*s*1.4,0,7);g.fill();
    // direction
    g.strokeStyle='#eee';g.beginPath();g.moveTo(x,y);g.lineTo(x+Math.cos(p.dir)*26*s*1.4,y+Math.sin(p.dir)*26*s*1.4);g.stroke();
    // nom + action
    g.globalAlpha=1;g.fillStyle='#ccc';g.font='11px monospace';g.textAlign='center';
    g.fillText(p.name,x,y-16*s*1.4-10);
    g.fillStyle='#777';g.fillText(p.action+(p.at?' '+p.at:''),x,y+16*s*1.4+14);
    // hp
    g.fillStyle='#222';g.fillRect(x-20,y-16*s*1.4-6,40,4);
    g.fillStyle=p.hp>50?'#5d5':p.hp>25?'#dd5':'#d55';g.fillRect(x-20,y-16*s*1.4-6,40*Math.max(0,p.hp)/100,4);
    // ult
    g.fillStyle='#111';g.fillRect(x-20,y+16*s*1.4+18,40,3);
    g.fillStyle='#a8f';g.fillRect(x-20,y+16*s*1.4+18,40*Math.min(1,p.ult/100),3);
    if(p.id===snap.me){g.strokeStyle='#fff';g.beginPath();g.arc(x,y,18*s*1.4,0,7);g.stroke();}
  }
  requestAnimationFrame(draw);
}draw();
</script>`;

let sseClients = new Set();
st.feed = [];
function startWatch(port) {
  const http = require('http');
  const srv = http.createServer((req, res) => {
    if (req.url === '/stream') {
      res.writeHead(200, { 'Content-Type': 'text/event-stream', 'Cache-Control': 'no-cache', Connection: 'keep-alive', 'Access-Control-Allow-Origin': '*' });
      res.write('retry: 1000\n\n'); sseClients.add(res);
      req.on('close', () => sseClients.delete(res));
    } else {
      res.writeHead(200, { 'Content-Type': 'text/html' });
      res.end(VIEW_HTML.replace('__MAPS__', JSON.stringify(MAPS)));
    }
  });
  srv.on('error', (e) => console.log(`[watch] port ${port} indisponible (${e.code}) — spectateur désactivé`));
  srv.listen(port, () => console.log(`[watch] spectateur -> http://localhost:${port}`));
}
setInterval(() => {
  if (!sseClients.size) return;
  const payload = JSON.stringify({ snap: st.snap, room: st.room, code: st.code, evs: st.feed.splice(0) });
  for (const c of sseClients) c.write(`data: ${payload}\n\n`);
}, 50);

// ---------- REPL : changer le bot à chaud ----------
// tape dans ce terminal : style boss|meta|meta2|fair|unkillable · plan X|off · lead N · quit
function startRepl() {
  process.stdin.setEncoding('utf8');
  let buf = '';
  process.stdin.on('data', (d) => {
    buf += d;
    let i;
    while ((i = buf.indexOf('\n')) >= 0) {
      const line = buf.slice(0, i).trim(); buf = buf.slice(i + 1);
      if (!line) continue;
      const [cmd, ...rest] = line.split(/\s+/);
      const arg = rest.join(' ');
      if (cmd === 'style' && ['boss', 'meta', 'meta2', 'fair', 'unkillable'].includes(arg)) { STYLE = arg; st.plan = []; st.press = null; console.log(`[bot] style -> ${arg}`); }
      else if (cmd === 'plan') { FORCE_PLAN = arg === 'off' || !arg ? null : arg; st.plan = []; console.log(`[bot] plan forcé -> ${FORCE_PLAN}`); }
      else if (cmd === 'lead' && !isNaN(+arg)) { LEAD = +arg; console.log(`[bot] lead -> ${LEAD}`); }
      else if (cmd === 'focus') { FOCUS = arg === 'off' || !arg ? null : arg; console.log(`[bot] focus -> ${FOCUS}`); }
      else if (cmd === 'quit' || cmd === 'exit') process.exit(0);
      else console.log('[cmd] style <boss|meta|meta2|fair|unkillable> | plan <nom|off> | lead <n> | focus <nom|off> | quit');
    }
  });
}

// ---------- --rejoin : énumération de codes room ----------
// alphabet estimé d'après les codes observés (pas de 0/1/O/I ambigus) : ~32 chars -> ~1M de combos
const ABC = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789';
const PREFIX = String(args.prefix || '').toUpperCase();
const SUFFIX = 4 - PREFIX.length;
const SPACE = 32 ** SUFFIX;
// énumération séquentielle sans remise : couverture totale garantie après SPACE essais.
// départ aléatoire + wrap-around -> deux runs ne refont pas le même ordre.
st.probeIdx = crypto.randomInt(SPACE);
st.probePass = 0;
const nextCode = () => {
  if (st.probeIdx >= SPACE) { st.probeIdx = 0; st.probePass++; console.log(`[rejoin] espace couvert — passe ${st.probePass + 1} (aucune room ouverte pour l'instant)`); }
  let i = st.probeIdx++, s = '';
  for (let k = 0; k < SUFFIX; k++) { s = ABC[i % 32] + s; i = Math.floor(i / 32); }
  st.probes = (st.probes || 0) + 1;
  return PREFIX + s;
};

// sonde auxiliaire : probe des codes ; si un join passe -> onFound(code), puis elle se ferme (slot libéré)
function spawnProbe(url, tag, onFound) {
  wsConnect(url).then(p => {
    p.onmsg = (s) => {
      let m; try { m = JSON.parse(s); } catch { return; }
      if (m.t === 'welcome' && m.code) { try { p.close(); } catch {} onFound(m.code); }
      else if (m.t === 'error' && !/Aucune room/i.test(m.msg || '')) console.log(`[rejoin${tag}] note: ${m.msg}`);
    };
    p.onclose = () => { if (!st.room) console.log(`[rejoin${tag}] sonde fermée`); };
    const iv = setInterval(() => {
      if (st.room) { clearInterval(iv); try { p.close(); } catch {} return; }
      if (st.joining) return; // un code trouvé : on n'épuise plus l'espace pendant le join
      try { p.send({ t: 'join', name: NAME, code: nextCode() }); } catch { clearInterval(iv); }
    }, 2); // ~400 joins/s par sonde — aucun rate-limit serveur sur l'oracle join
  }).catch(() => {});
}

async function main() {
  console.log(`[bot] ${NAME} (${STYLE}) -> wss://${HOST}/ws`);
  if (REC_FD != null) console.log('[rec] enregistrement actif');
  const ws = await wsConnect(`wss://${HOST}/ws`);
  ws.onclose = () => { console.log('[bot] connexion fermée'); process.exit(0); };
  ws.onmsg = (s) => {
    let m; try { m = JSON.parse(s); } catch { return; }
    if (m.t === 'welcome') { st.id = m.id; st.code = m.code; rec({ t: 'welcome', id: m.id, code: m.code }); console.log(`[bot] en ligne, room ${m.code}`); }
    else if (m.t === 'room') {
      st.room = m; st.phase = m.phase;
      rec({ t: 'room', phase: m.phase, map: m.map, host: m.host, players: m.players });
      if (m.phase === 'intermission' && args.code) { /* vote pas géré, tant pis */ }
    }
    else if (m.t === 'snap') { st.snap = m; st.tick = m.tick; st.snapAt = Date.now(); rec({ t: 'snap', tick: m.tick, me: st.id, players: m.players, projs: m.projs }); }
    else if (m.t === 'ev') {
      const names = new Map((st.snap?.players || []).map(p => [p.id, p.name]));
      const nm = (id) => names.get(id) || st.room?.players?.find(p => p.id === id)?.name || `#${id}`;
      for (const e of m.list) {
        rec({ t: 'ev', tick: st.tick, e });
        if (e.k === 'secret') {
          st.feed.push({ t: `✦ ${nm(e.id)} : ${e.secret}` });
          if (e.id === st.id) console.log(`[bot] TECHNIQUE SECRÈTE : ${e.secret}`);
        }
        if (e.k === 'death') {
          st.feed.push({ t: `✕ ${nm(e.v)} ${e.by ? 'tué par ' + nm(e.by) : "s'est effacé"}` });
          if (e.by === st.id) console.log(`[bot] kill sur ${nm(e.v)}`);
          if (e.v === st.id) console.log(`[bot] mort (par ${e.by ? nm(e.by) : 'la chute'})`);
        }
      }
    }
    else if (m.t === 'error') {
      // erreurs en vol sur des codes aléatoires : pendant la fenêtre de grâce post-découverte on les ignore
      if (st.joining && Date.now() < st.joinGate) { /* stale */ }
      else if (st.joining) { console.log(`[rejoin] join de ${st.joining} refusé (${m.msg}) — reprise de l'énumération`); st.joining = null; }
      else if (args.rejoin && !/Aucune room/i.test(m.msg || '')) console.log('[bot] erreur serveur:', m.msg);
      else if (!args.rejoin) console.log('[bot] erreur serveur:', m.msg);
    }
  };

  if (args.rejoin) {
    // énumération séquentielle partagée : N sondes puisent dans le même compteur -> zéro doublon,
    // couverture garantie de l'espace (~1M) — sondes auxiliaires ouvertes décalées (rate-limit CF)
    const N = Math.max(1, Math.min(16, args.rejoin === true ? 1 : +args.rejoin || 1));
    st.probes = 0; st.probeT0 = Date.now();
    console.log(`[rejoin] énumération sur ${N} connexion(s), ~${N * 300} codes/s — espace ${SPACE} codes`);
    const mainIv = setInterval(() => {
      if (st.room) { clearInterval(mainIv); return; }
      if (st.joining) return; // join avec un code trouvé en cours
      ws.send({ t: 'join', name: NAME, code: nextCode() });
    }, 2);
    setInterval(() => {
      if (st.room) return;
      const rate = st.probes / ((Date.now() - st.probeT0) / 1000 || 1);
      const eta = (SPACE - (st.probeIdx)) / Math.max(1, rate);
      console.log(`[rejoin] ${st.probes} essais · ${(100 * st.probeIdx / SPACE).toFixed(1)}% couvert · ${rate.toFixed(0)}/s · ETA ${eta.toFixed(0)}s`);
    }, 10000);
    for (let k = 1; k < N; k++) setTimeout(() => {
      if (st.room) return;
      spawnProbe(`wss://${HOST}/ws`, k, (code) => {
        if (st.room || st.joining) return;
        st.joining = code;
        st.joinGate = Date.now() + 700; // ignore les erreurs encore en vol des codes aléatoires
        console.log(`[rejoin] room trouvée : ${code} après ${st.probes} essais — join en cours`);
        setTimeout(() => ws.send({ t: 'join', name: NAME, code }), 350); // le slot de la sonde se libère
        setTimeout(() => { // failsafe : join perdu ou refus masqué par la fenêtre -> reprise
          if (st.joining === code && !st.room) { console.log(`[rejoin] join de ${code} sans réponse — reprise`); st.joining = null; }
        }, 4000);
      });
    }, 2000 * k);
  } else {
    ws.send(args.code ? { t: 'join', name: NAME, code: String(args.code).toUpperCase() } : { t: 'create', name: NAME });
  }

  if (args.watch) startWatch(args.watch === true ? 8377 : +args.watch);
  startRepl();
  console.log('[cmd] style <boss|meta|meta2|fair|unkillable> | plan <nom|off> | lead <n> | focus <nom|off> | quit');

  if (DEBUG) setInterval(() => {
    const me = meP();
    if (!me) return;
    console.log(`[dbg] act=${me.action}@${me.at} prev=${me.prev}@${me.prevT} pend=${me.pend} lock=${me.chainLock} ult=${me.ult} hp=${me.hp} plan=${st.plan.map(s => s.prev ? `${s.btn}:${s.prev}->${s.to}` : s.start || s.hold || 'bit').join(' ')}`);
  }, 800);

  // hôte : choisit la map si --map, puis lance la partie
  setInterval(() => {
    if (!args.code && st.room && st.phase === 'lobby') {
      if (args.map && st.room.host === st.id && st.room.map !== args.map) ws.send({ t: 'map', map: args.map });
      const others = st.room.players.length - 1;
      const waited = (Date.now() - st.startSentAt) / 1000;
      if (st.startSentAt === 0) st.startSentAt = Date.now();
      if (others >= 1 || waited >= AUTOSTART) {
        if (st.room.host === st.id) { ws.send({ t: 'start' }); st.startSentAt = Date.now() + 6e5; }
      }
    }
  }, 1000);

  // boucle d'inputs ~60Hz
  setInterval(() => {
    if (st.phase !== 'game' || !st.snap) return;
    const me0 = meP();
    const f = me0 && me0.alive ? steerSafe(decideFrame(), me0) : decideFrame();
    ws.send({ t: 'input', seq: ++st.seq, mx: +f.mx.toFixed(4), my: +f.my.toFixed(4), aim: +f.aim.toFixed(4), btn: f.btn });
  }, 16);
}
main().catch(e => { console.error('[bot] fatal:', e.message); process.exit(1); });
