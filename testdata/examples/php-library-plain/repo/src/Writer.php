<?php

declare(strict_types=1);

namespace Acme\Invoices;

/**
 * Turns an invoice into text that a person can read.
 */
interface Writer
{
    public function write(Invoice $invoice): string;
}
