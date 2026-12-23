<?php

declare(strict_types=1);

namespace Acme\Invoices\Writer;

use Acme\Invoices\{Invoice, Writer};

final class TextWriter implements Writer
{
    public function write(Invoice $invoice): string
    {
        return (string) $invoice->total()->cents;
    }
}
