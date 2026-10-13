<?php
require_once 'db.php';

$user = current_user();
if (!$user) {
    header('Location: index.php');
    exit;
}

$msg = "";

if ($_SERVER['REQUEST_METHOD'] === 'POST' && isset($_FILES['fichier'])) {
    $nom = $_FILES['fichier']['name'];
    // Aucune vérification : extension, type MIME, taille, contenu...
    $contenu = base64_encode(file_get_contents($_FILES['fichier']['tmp_name']));
    $db->exec("INSERT INTO files (username, filename, content) VALUES ('$user', '$nom', '$contenu')");
    $msg = "Fichier '$nom' enregistré.";
}

$files = $db->query("SELECT id, username, filename FROM files ORDER BY id DESC")->fetchAll(PDO::FETCH_ASSOC);
?>
<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>TRON - File Transfer</title>
    <link rel="stylesheet" href="style.css">
</head>
<body>

<h1>F I L E &nbsp; T R A N S F E R</h1>
<div class="subtitle">// USER: <?= strtoupper($user) ?> — DATA STREAM ACTIVE //</div>

<div class="nav">
    [ <a href="home.php">&lt; GRID FORUM</a> ] &nbsp; [ <a href="logout.php">DISCONNECT</a> ]
</div>

<hr class="neon-hr">

<div class="panel">
    <form method="POST" enctype="multipart/form-data">
        <input type="file" name="fichier">
        <button type="submit">&gt; UPLOAD &lt;</button>
    </form>
    <p class="subtitle" style="letter-spacing:2px;"><?= $msg ?></p>
</div>

<h2>&lt; STORED FILES &gt;</h2>
<?php foreach ($files as $f): ?>
    <div class="msg">
        <?= $f['filename'] ?> <span style="color:#225566">(by <?= $f['username'] ?>)</span>
        — <a href="download.php?id=<?= $f['id'] ?>">DOWNLOAD</a>
    </div>
<?php endforeach; ?>

<div class="footer">
    END OF LINE &nbsp;|&nbsp; (C) 1982 ENCOM INTERNATIONAL
</div>

</body>
</html>
