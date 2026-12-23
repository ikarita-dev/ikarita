<?php

declare(strict_types=1);

namespace Acme\Invoices;

/**
 * An amount in cents.
 */
final class Money
{
    public function __construct(public int $cents)
    {
    }

    public function plus(self $other): self
    {
        return new self($this->cents + $other->cents);
    }
}
