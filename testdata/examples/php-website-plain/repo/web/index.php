<?php

/**
 * The first page of the price list: it shows the prices of today.
 */

require __DIR__ . '/../lib/db.php';
require_once dirname(__DIR__) . '/lib/format.php';

$list = new PriceList();
?>
<h1>Prices</h1>
<p><?= format_price($list->today()) ?></p>
