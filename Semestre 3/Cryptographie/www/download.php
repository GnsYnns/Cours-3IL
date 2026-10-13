<?php
require_once 'db.php';

// Injection SQL possible sur id, aucun contrôle d'accès
$f = $db->query("SELECT * FROM files WHERE id = {$_GET['id']}")->fetch(PDO::FETCH_ASSOC);
if ($f) {
    header('Content-Type: application/octet-stream');
    header('Content-Disposition: attachment; filename="' . $f['filename'] . '"');
    echo base64_decode($f['content']);
}
