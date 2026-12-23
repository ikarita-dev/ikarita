<?php

namespace Acme\Parts;

/**
 * Calls a method with the named argument `list`, which PHP accepts: the map reads the whole file.
 */
final class ListArgument
{
    public function run(MethodError $target): Clean
    {
        $target->show(title: 'All', list: [1, 2]);

        return new Clean();
    }
}
