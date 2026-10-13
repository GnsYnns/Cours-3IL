<?php
$db = new PDO('sqlite:/var/www/data/app.db');
$db->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_SILENT);

// Vérifie la "session" : juste un cookie base64, vérifiable par personne
function current_user() {
    global $db;
    if (empty($_COOKIE['SESSION'])) return null;
    $sid = $_COOKIE['SESSION'];
    $stmt = $db->query("SELECT username FROM sessions WHERE session_id = '$sid'");
    $r = $stmt->fetch(PDO::FETCH_ASSOC);
    return $r ? $r['username'] : null;
}
