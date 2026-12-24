<?php

namespace App\Task;

use Symfony\Component\Scheduler\Attribute\AsPeriodicTask;

final class Cleaner
{
    #[AsPeriodicTask(frequency: '1 day', from: '04:00')]
    public function clean(): void
    {
    }
}
