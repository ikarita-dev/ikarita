<?php

namespace App\Command;

use App\Mail\ReminderMailer;
use Symfony\Component\Console\Attribute\AsCommand;
use Symfony\Component\Console\Command\Command;

#[AsCommand(name: 'app:remind|app:late', description: 'Reminds each late reader')]
final class RemindCommand extends Command
{
    public function __construct(private ReminderMailer $mailer)
    {
        parent::__construct();
    }
}
