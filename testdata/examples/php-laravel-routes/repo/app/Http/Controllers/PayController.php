<?php

namespace App\Http\Controllers;

use App\Mail\OrderPaid;
use App\Models\Order;

/**
 * Takes the payment of one order and sends its receipt.
 */
class PayController extends Controller
{
    public function __invoke(Order $order, ?string $step = null)
    {
        return new OrderPaid($order);
    }

    public function debug()
    {
        return [];
    }
}
