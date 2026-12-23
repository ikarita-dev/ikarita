<?php

namespace App\Message;

/**
 * Asks the queue to close a ticket.
 */
final readonly class CloseTicket
{
    public function __construct(public int $ticket)
    {
    }
}
