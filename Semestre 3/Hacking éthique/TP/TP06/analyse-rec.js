#!/usr/bin/env node
// Analyse un fichier .jsonl produit par `node encre-bot.js --record f.jsonl`
// Usage : node analyse-rec.js rec-xxx.jsonl
// Stats par adversaire : actions, engages, parades, ruptures, contexte de nos morts.
'use strict';
const fs = require('fs');

const file = process.argv[2];
if (!file) { console.log('usage: node analyse-rec.js <fichier.jsonl>'); process.exit(1); }

const ATTACK = new Set(['l1','l2','l3','lunge','spin','flurry','dashStrike','exec','riposte','heavy','ranged','ult','danse','jugement','spectre','blink']);
const CHARGE = new Set(['heavyCharge','rangedCharge']);

let me = null;
const players = {};          // id -> { name, snaps, actions:{}, engages:{}, counters, ruptures, secrets:{}, kills, deaths }
const deaths = [];           // {tick, v, by}
const snaps = [];            // derniers snaps pour contexte
let lastMap = null;

for (const line of fs.readFileSync(file, 'utf8').split('\n')) {
  if (!line.trim()) continue;
  let m; try { m = JSON.parse(line); } catch { continue; }
  if (m.t === 'welcome') me = m.id;
  else if (m.t === 'room') { if (m.map) lastMap = m.map; }
  else if (m.t === 'snap') {
    snaps.push(m); // tout gardé en mémoire (~1.5KB/snap, 20Hz -> ok pour des sessions de jeu)
    const prev = snaps[snaps.length - 2];
    for (const p of m.players || []) {
      const P = players[p.id] ??= { name: p.name, snaps: 0, actions: {}, engages: {}, counters: 0, ruptures: 0, whiffs: 0, secrets: {}, kills: 0, deaths: 0, lastAction: '', lastStagger: 0 };
      P.snaps++;
      P.actions[p.action] = (P.actions[p.action] || 0) + 1;
      if (p.counterT > 0 && P.lastAction !== 'counter') P.counters++;
      P.lastAction = p.counterT > 0 ? 'counter' : p.action;
      // engage = transition vers une action d'attaque
      const old = prev?.players.find(q => q.id === p.id);
      if (old && p.action !== old.action && ATTACK.has(p.action)) {
        P.engages[p.action] = (P.engages[p.action] || 0) + 1;
      }
      // rupture : dash alors qu'on était staggered juste avant
      if (old && old.action === 'stagger' && p.action === 'dash') P.ruptures++;
      // whiff : fin d'attaque sans avoir touché (taken de l'adversaire inchangé est trop complexe -> approx via hits)
      if (old && ATTACK.has(old.action) && p.action === 'idle' && !p.hits?.length) P.whiffs++;
    }
  }
  else if (m.t === 'ev') {
    const e = m.e;
    if (e.k === 'death') {
      deaths.push({ tick: m.tick, v: e.v, by: e.by });
      if (players[e.by]) players[e.by].kills++;
      if (players[e.v]) players[e.v].deaths++;
    }
    if (e.k === 'secret' && players[e.id]) {
      players[e.id].secrets[e.secret] = (players[e.id].secrets[e.secret] || 0) + 1;
    }
    if (e.k === 'hit' && players[e.a]) players[e.a].hits = (players[e.a].hits || 0) + 1;
  }
}

const total = Math.max(1, Object.values(players).reduce((s, p) => s + p.snaps, 0) / Object.keys(players).length || 1);
console.log(`map: ${lastMap || '?'} · ${(total / 20).toFixed(0)}s de jeu enregistré · bot = id ${me}\n`);

for (const [id, P] of Object.entries(players)) {
  const tag = +id === me ? ' [BOT]' : '';
  const dur = (P.snaps / 20).toFixed(0);
  const top = Object.entries(P.actions).sort((a, b) => b[1] - a[1]).slice(0, 8)
    .map(([a, n]) => `${a} ${(100 * n / P.snaps).toFixed(0)}%`).join(' | ');
  const eng = Object.entries(P.engages).sort((a, b) => b[1] - a[1]).map(([a, n]) => `${a}×${n}`).join(' ');
  const sec = Object.entries(P.secrets).map(([s, n]) => `${s}×${n}`).join(' ') || '-';
  console.log(`=== ${P.name}${tag} · ${dur}s · ${P.kills}K/${P.deaths}M`);
  console.log(`  temps: ${top}`);
  console.log(`  engages: ${eng || '-'}`);
  console.log(`  parades:${P.counters} ruptures:${P.ruptures} whiffs:${P.whiffs} secrets: ${sec}`);
}

// contexte de nos morts : séquence d'actions du tueur et de nous à -60/-40/-20/0 ticks
if (me != null) {
  console.log('\n=== contexte de nos morts ===');
  const at = (tick) => { let s = null; for (const x of snaps) if (x.tick <= tick) s = x; else break; return s; };
  for (const d of deaths.filter(d => d.v === me)) {
    if (!d.by) { console.log(`  tick ${d.tick}: chute`); continue; }
    const seq = [];
    for (const back of [60, 40, 20, 0]) {
      const s = at(d.tick - back);
      const k = s?.players.find(p => p.id === d.by), m2 = s?.players.find(p => p.id === me);
      if (k && m2) seq.push(`-${back}t: ${k.action}→${m2.action}@${Math.hypot(k.x - m2.x, k.y - m2.y).toFixed(0)}px`);
    }
    console.log(`  tick ${d.tick}: par ${players[d.by]?.name || d.by} · ${seq.join('  ') || 'snaps hors fenêtre'}`);
  }
}
