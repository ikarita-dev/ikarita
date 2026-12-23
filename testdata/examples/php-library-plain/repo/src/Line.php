<?php

declare(strict_types=1);

namespace Acme\Invoices;

/**
 * One line of an invoice.
 */
final class Line
{
    public function __construct(public string $text, public Money $price)
    {
    }
}
