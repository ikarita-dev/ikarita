<?php

namespace App\Console\Commands;

use Illuminate\Console\Command;

/**
 * Sends a warning to each town before a storm.
 */
class WarnOfStorms extends Command
{
    protected $signature = 'storms:warn {--loud}';

    public function handle(): int
    {
        return 0;
    }
}
