<?php

namespace App\Console\Commands;

use Illuminate\Console\Attributes\Signature;
use Illuminate\Console\Command;

#[Signature('oven:heat {oven} {--to=180}')]
class HeatOven extends Command
{
    public function handle(): int
    {
        return 0;
    }
}
