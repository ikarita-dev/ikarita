<?php

namespace Acme\Parts;

/**
 * Has an error in one method: only that statement is hidden.
 */
final class MethodError
{
    public function broken(): void
    {
        $total = ;
    }

    public function show(string $title, array $list): Clean
    {
        return new Clean();
    }
}
