<?php

namespace App\Providers;

use App\Contracts\Gateway;
use App\Services\Billing\StripeGateway;
use Illuminate\Support\ServiceProvider;

class AppServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->app->bind(Gateway::class, StripeGateway::class);
    }
}
