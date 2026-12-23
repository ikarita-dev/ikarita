<?php

namespace App\Mail;

use Symfony\Bridge\Twig\Mime\TemplatedEmail;

/**
 * Reminds a reader of a book that is late.
 */
final class ReminderMailer
{
    public function email(): TemplatedEmail
    {
        return (new TemplatedEmail())
            ->htmlTemplate('mail/reminder.html.twig')
            ->textTemplate('mail/reminder.txt.twig');
    }
}
