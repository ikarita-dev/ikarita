<?php

namespace App\Services\Billing;

use App\Models\Order;

/** Class Receipt */
final class Receipt
{
    public function __construct(private Order $order)
    {
    }

    public function total(): string
    {
        return format_price($this->order->total);
    }
}
