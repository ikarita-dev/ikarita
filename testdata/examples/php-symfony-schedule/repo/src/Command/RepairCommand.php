<?php

namespace App\Command;

use Symfony\Component\Console\Attribute\AsCommand;
use Symfony\Component\Console\Command\Command;
use Symfony\Component\Scheduler\Attribute\AsCronTask;

#[AsCommand(name: 'bikes:repair', description: 'Lists the bikes to repair')]
#[AsCronTask('30 6 * * *', timezone: 'Europe/Paris')]
final class RepairCommand extends Command
{
}
