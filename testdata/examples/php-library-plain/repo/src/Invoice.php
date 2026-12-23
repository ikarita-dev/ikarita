<?php

declare(strict_types=1);

namespace Acme\Invoices;

/**
 * The lines that a customer pays, and their sum.
 */
final class Invoice
{
    /** @param list<Line> $lines */
    public function __construct(private array $lines)
    {
    }

    public function total(): Money
    {
        return array_reduce($this->lines, fn (Money $sum, Line $line) => $sum->plus($line->price), new Money(0));
    }
}
