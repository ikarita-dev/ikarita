<?php

$db = new PDO('mysql:host=localhost;dbname=shop', 'root', 'invented-secret-five');
$old = pg_connect($_ENV['OLD_DB']);
