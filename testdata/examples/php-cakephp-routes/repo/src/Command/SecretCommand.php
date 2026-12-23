<?php
declare(strict_types=1);

namespace App\Command;

use Cake\Command\Command;

class SecretCommand extends Command
{
    public static function defaultName(): string
    {
        return getenv('SECRET_NAME');
    }
}
