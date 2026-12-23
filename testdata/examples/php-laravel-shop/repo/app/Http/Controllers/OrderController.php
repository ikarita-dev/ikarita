<?php

namespace App\Http\Controllers;

use App\Events\OrderPaid;
use App\Models\Order;
use App\Services\Billing\RefundOrder;

/**
 * Shows an order to its customer and gives the money back.
 */
class OrderController extends Controller
{
    public function show(Order $order)
    {
        return view('orders.show', ['order' => $order]);
    }

    public function refund(Order $order, RefundOrder $refund)
    {
        $refund->run($order);
        OrderPaid::dispatch($order);

        return back();
    }
}
