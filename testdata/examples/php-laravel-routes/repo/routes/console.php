<?php

use Illuminate\Support\Facades\Artisan;

Artisan::command('oven:clean {--deep}', function () {
    $this->info('Clean.');
});
