<?php

namespace App;

use Stripe\Charge;

/** Takes the money with Stripe, which the package cashier brings. */
final class Pay
{
    public function run(): void
    {
        Charge::create(['key' => config('services.key')]);
    }
}
