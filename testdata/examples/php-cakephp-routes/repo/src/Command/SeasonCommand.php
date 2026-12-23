<?php
declare(strict_types=1);

namespace App\Command;

use Cake\Command\Command;

class SeasonCommand extends Command
{
    public static function defaultName(): string
    {
        return 'season:open';
    }
}
