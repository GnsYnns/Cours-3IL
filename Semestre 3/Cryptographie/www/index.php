<?php
require_once 'db.php';

$msg = "";

if ($_SERVER['REQUEST_METHOD'] === 'POST') {
    $u = $_POST['username'];
    $p = $_POST['password'];

    // Requête vulnérable (injection SQL + mot de passe en clair)
    $row = $db->query("SELECT * FROM users WHERE username = '$u' AND password = '$p'")->fetch(PDO::FETCH_ASSOC);

    if ($row) {
        // Session prévisible : base64(username), forgeable trivialement
        $session_id = base64_encode($row['username']);
        $db->exec("INSERT INTO sessions (session_id, username) VALUES ('$session_id', '{$row['username']}')");
        setcookie('SESSION', $session_id, 0, '/');
        header('Location: home.php');
        exit;
    }
    $msg = "IDENTIFIANTS INCORRECTS.";
}
?>
<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>TRON - Light Cycle</title>
    <link rel="stylesheet" href="style.css">
</head>
<body>

<h1>T R O N</h1>
<div class="subtitle">// LIGHT CYCLE PROTOCOL — CYAN: TOI (fleches/ZQSD) — ORANGE: LE MCP — ESPACE: REJOUER //</div>

<canvas id="game" width="900" height="500"></canvas>
<div id="score" class="subtitle" style="letter-spacing:3px; font-size:18px;">TOI 0 — 0 MCP</div>

<br>
<button onclick="document.getElementById('loginPanel').style.display='flex'">&gt; LOG IN &lt;</button>

<!-- Panneau de login modal -->
<div id="loginPanel" class="modal" <?= $msg ? 'style="display:flex"' : '' ?>>
    <div class="panel">
        <div class="subtitle" style="letter-spacing:4px;">CONNEXION AU SYSTEME</div>
        <form method="POST">
            <input type="text" name="username" placeholder="UTILISATEUR" autofocus>
            <input type="password" name="password" placeholder="MOT DE PASSE">
            <button type="submit">&gt; ACCESS &lt;</button>
        </form>
        <p class="error"><?= $msg ?></p>
        <button style="border-color:#ff6600; color:#ffaa00; box-shadow:0 0 12px #ff6600;"
                onclick="document.getElementById('loginPanel').style.display='none'">ABORT</button>
    </div>
</div>

<div class="footer">
    END OF LINE &nbsp;|&nbsp; (C) 1982 ENCOM INTERNATIONAL &nbsp;|&nbsp; GREETINGS, PROGRAMS
</div>

<script>
const canvas = document.getElementById('game');
const ctx = canvas.getContext('2d');
const CELL = 10, COLS = 90, ROWS = 50;

let grid, bikes, running, scoreP = 0, scoreAI = 0;
const scoreEl = document.getElementById('score');

function newGame() {
    grid = Array.from({length: ROWS}, () => Array(COLS).fill(0));
    bikes = [
        {x: 15, y: 25, dx: 1, dy: 0, color: '#00e5ff', alive: true, player: true},
        {x: 74, y: 25, dx: -1, dy: 0, color: '#ff6600', alive: true, ai: true}
    ];
    grid[25][15] = 1; grid[25][74] = 2;
    running = true;
    draw();
}

const KEYS = {
    ArrowUp: [0,-1], ArrowDown: [0,1], ArrowLeft: [-1,0], ArrowRight: [1,0],
    z: [0,-1], s: [0,1], q: [-1,0], d: [1,0],
    w: [0,-1], a: [-1,0]
};

document.addEventListener('keydown', e => {
    if (e.key === ' ' && !running) { e.preventDefault(); newGame(); return; }
    const d = KEYS[e.key];
    if (!d) return;
    e.preventDefault();
    const p = bikes[0];
    if (d[0] !== -p.dx || d[1] !== -p.dy) { p.ndx = d[0]; p.ndy = d[1]; }
});

function aiMove(b) {
    const options = [[1,0],[-1,0],[0,1],[0,-1]].filter(d =>
        !(d[0] === -b.dx && d[1] === -b.dy));
    let best = null, bestScore = -1;
    for (const d of options) {
        const nx = b.x + d[0], ny = b.y + d[1];
        if (nx < 0 || ny < 0 || nx >= COLS || ny >= ROWS || grid[ny][nx]) continue;
        let space = 0, cx = nx, cy = ny;
        while (cx >= 0 && cy >= 0 && cx < COLS && cy < ROWS && !grid[cy][cx] && space < 15) {
            space++; cx += d[0]; cy += d[1];
        }
        const s = space + Math.random() * 3;
        if (s > bestScore) { bestScore = s; best = d; }
    }
    if (best) { b.dx = best[0]; b.dy = best[1]; }
}

function step() {
    for (const b of bikes) {
        if (!b.alive) continue;
        if (b.ai) aiMove(b);
        else if (b.ndx !== undefined) { b.dx = b.ndx; b.dy = b.ndy; }
        b.x += b.dx; b.y += b.dy;
        if (b.x < 0 || b.y < 0 || b.x >= COLS || b.y >= ROWS || grid[b.y][b.x]) {
            b.alive = false;
        } else {
            grid[b.y][b.x] = b.player ? 1 : 2;
        }
    }
    draw();
    if (!bikes[0].alive || !bikes[1].alive) {
        running = false;
        if (!bikes[0].alive && !bikes[1].alive) endText('DERESOLUTION MUTUELLE');
        else if (!bikes[1].alive) { scoreP++; endText('VICTOIRE - LE MCP EST DEREZZ'); }
        else { scoreAI++; endText('DEREZZED - GAME OVER'); }
        scoreEl.textContent = 'TOI ' + scoreP + ' — ' + scoreAI + ' MCP';
    }
}

function draw() {
    ctx.fillStyle = '#000';
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.strokeStyle = 'rgba(0,80,120,0.25)';
    ctx.lineWidth = 0.5;
    for (let x = 0; x <= COLS; x++) { ctx.beginPath(); ctx.moveTo(x*CELL, 0); ctx.lineTo(x*CELL, canvas.height); ctx.stroke(); }
    for (let y = 0; y <= ROWS; y++) { ctx.beginPath(); ctx.moveTo(0, y*CELL); ctx.lineTo(canvas.width, y*CELL); ctx.stroke(); }
    for (let y = 0; y < ROWS; y++)
        for (let x = 0; x < COLS; x++) {
            if (!grid[y][x]) continue;
            ctx.fillStyle = grid[y][x] === 1 ? '#0099cc' : '#cc4400';
            ctx.fillRect(x*CELL, y*CELL, CELL, CELL);
        }
    for (const b of bikes) {
        if (!b.alive) continue;
        ctx.shadowColor = b.color;
        ctx.shadowBlur = 15;
        ctx.fillStyle = b.color;
        ctx.fillRect(b.x*CELL-1, b.y*CELL-1, CELL+2, CELL+2);
        ctx.shadowBlur = 0;
    }
}

function endText(t) {
    ctx.fillStyle = 'rgba(0,0,0,0.6)';
    ctx.fillRect(0, canvas.height/2 - 30, canvas.width, 60);
    ctx.fillStyle = '#00e5ff';
    ctx.shadowColor = '#00e5ff';
    ctx.shadowBlur = 20;
    ctx.font = 'bold 22px Courier New';
    ctx.textAlign = 'center';
    ctx.fillText(t + ' — [ESPACE]', canvas.width/2, canvas.height/2 + 8);
    ctx.shadowBlur = 0;
}

// Fermer le modal si clic en dehors du panneau
document.getElementById('loginPanel').addEventListener('click', e => {
    if (e.target.id === 'loginPanel') e.target.style.display = 'none';
});

newGame();
setInterval(() => { if (running) step(); }, 60);
</script>

</body>
</html>
