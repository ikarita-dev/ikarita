<?php
declare(strict_types=1);

namespace App;

use App\Command\WaterCommand;
use Cake\Console\CommandCollection;
use Cake\Http\BaseApplication;

class Application extends BaseApplication
{
    public function console(CommandCollection $commands): CommandCollection
    {
        $commands = parent::console($commands);
        $commands->add('garden water', WaterCommand::class);

        return $commands;
    }
}
