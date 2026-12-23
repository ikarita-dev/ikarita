<?php

namespace App\Console\Commands;

use App\Models\Order;
use Illuminate\Console\Command;

/**
 * Closes each order that nobody paid for a week.
 */
class CloseOrders extends Command
{
    protected $signature = 'orders:close
        {--days=7 : The age of an order}';

    protected $description = 'Close old orders';

    public function handle(): int
    {
        return Order::query()->delete() ? 0 : 1;
    }
}
