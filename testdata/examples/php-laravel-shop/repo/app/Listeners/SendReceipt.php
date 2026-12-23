<?php

namespace App\Listeners;

use App\Events\OrderPaid;
use App\Jobs\StoreReceipt;

class SendReceipt
{
    public function handle(OrderPaid $event): void
    {
        StoreReceipt::dispatch($event->order);
    }
}
