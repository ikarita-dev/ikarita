<?php

namespace Acme\Parts;

use Acme\Parts\Clean as First;

function broken( {

/**
 * Comes after an error at the top of the file: the map does not read it.
 */
final class TopError
{
    public function late(): ListArgument
    {
        return new ListArgument();
    }
}
