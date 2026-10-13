<?php
$db = new PDO('sqlite:/var/www/data/app.db');

// Mots de passe stockés EN CLAIR (vulnérable)
$db->exec("CREATE TABLE users (
    id INTEGER PRIMARY KEY,
    username TEXT,
    password TEXT,
    role TEXT
)");

$db->exec("INSERT INTO users (username, password, role) VALUES
    ('admin', 'admin', 'admin'),
    ('alice', 'password', 'user'),
    ('bob', '123456', 'user'),
    ('user', 'user', 'user')
");

// Sessions stockées en clair dans la base
$db->exec("CREATE TABLE sessions (
    id INTEGER PRIMARY KEY,
    session_id TEXT,
    username TEXT
)");

$db->exec("CREATE TABLE messages (
    id INTEGER PRIMARY KEY,
    username TEXT,
    content TEXT
)");

// Fichiers uploadés stockés en clair dans la base
$db->exec("CREATE TABLE files (
    id INTEGER PRIMARY KEY,
    username TEXT,
    filename TEXT,
    content TEXT
)");

$db->exec("INSERT INTO messages (username, content) VALUES
    ('admin', 'Bienvenue sur le forum du TP !'),
    ('alice', 'Mon mot de passe est password, chut !')
");

echo "Base initialisée.\n";
