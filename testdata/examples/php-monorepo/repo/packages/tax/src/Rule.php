<?php

namespace Acme\Tax;

use Acme\Money\Amount;

/**
 * The tax of one country.
 */
final class Rule
{
    public function apply(Amount $amount): Amount
    {
        return $amount;
    }
}
