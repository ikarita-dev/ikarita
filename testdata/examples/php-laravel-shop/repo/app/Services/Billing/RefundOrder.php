<?php

namespace App\Services\Billing;

use App\Contracts\Gateway;
use App\Models\Order;

/**
 * Gives the money of an order back and writes the receipt.
 */
final class RefundOrder
{
    public function __construct(private Gateway $gateway)
    {
    }

    public function run(Order $order): Receipt
    {
        $this->gateway->refund($order->payment);

        return new Receipt($order);
    }
}
