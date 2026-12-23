<?php

namespace App\Events;

use App\Models\Order;

/**
 * Says that a customer paid an order.
 */
class OrderPaid
{
    public function __construct(public Order $order)
    {
    }
}
