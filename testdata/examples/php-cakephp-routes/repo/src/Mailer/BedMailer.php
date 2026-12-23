<?php
declare(strict_types=1);

namespace App\Mailer;

use Cake\Mailer\Mailer;

class BedMailer extends Mailer
{
    public function free(string $email): void
    {
        $this->setTo($email)->viewBuilder()->setTemplate('bed_free');
    }
}
