<?php

/**
 * Functions for texts, with no class.
 */

/**
 * Makes a text shorter.
 */
function shorten(string $text): string
{
    return substr($text, 0, 10);
}
