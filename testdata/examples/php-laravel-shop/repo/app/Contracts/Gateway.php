<?php

namespace App\Contracts;

/**
 * What the shop needs from a payment service.
 */
interface Gateway
{
    public function refund(string $payment): void;
}
