<?php

namespace App\Jobs;

use Illuminate\Contracts\Queue\ShouldQueue;

/**
 * Asks each town for its temperature.
 */
class MeasureTowns implements ShouldQueue
{
    public function handle(): void
    {
    }

    public static function check(): void
    {
    }
}
