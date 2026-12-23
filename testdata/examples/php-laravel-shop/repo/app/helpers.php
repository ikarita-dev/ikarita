<?php

/**
 * Small functions that each part of the shop uses.
 */

if (! function_exists('format_price')) {
    function format_price(int $cents): string
    {
        return number_format($cents / 100, 2);
    }
}
