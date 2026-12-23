<?php

namespace App\Observers;

use App\Models\Order;

/**
 * Writes each change of an order to the history of the shop.
 */
class OrderObserver
{
    public function updated(Order $order): void
    {
    }
}
