<?php

namespace App\Command;

use Symfony\Component\Console\Attribute\AsCommand;

final class LoanCommands
{
    #[AsCommand('loan:close')]
    public function close(): int
    {
        return 0;
    }
}
