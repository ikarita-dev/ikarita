<?php

namespace App\Services\Billing;

use App\Contracts\Gateway;
use Stripe\Refund;

/**
 * Moves the money with Stripe.
 */
final class StripeGateway implements Gateway
{
    public function refund(string $payment): void
    {
        Refund::create(['payment_intent' => $payment]);
    }
}
