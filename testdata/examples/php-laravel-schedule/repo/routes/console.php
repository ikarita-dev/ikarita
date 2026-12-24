<?php

use App\Jobs\MeasureTowns;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Schedule;

Artisan::command('towns:count', function () {
    $this->info('10');
})->daily();

Schedule::command('storms:warn --loud')
    ->dailyAt('03:10')
    ->environments(['production']);
Schedule::command('storms:warn')->weekly()->mondays()->at('13:00');
Schedule::command('model:prune')->daily()->name('prune old measures');
Schedule::call(fn () => cache()->flush())->cron('0 2 * * *');
Schedule::call([MeasureTowns::class, 'check'])->everyTenMinutes();
Schedule::exec('node bin/chart.js')->quarterly();

foreach (config('weather.towns') as $town) {
    Schedule::command("towns:measure {$town}")->hourly();
}
