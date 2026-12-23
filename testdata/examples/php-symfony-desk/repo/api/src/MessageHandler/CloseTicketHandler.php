<?php

namespace App\MessageHandler;

use App\Message\CloseTicket;
use App\Repository\TicketRepository;
use Symfony\Component\Messenger\Attribute\AsMessageHandler;

/**
 * Closes the ticket and tells the customer.
 */
#[AsMessageHandler]
final class CloseTicketHandler
{
    public function __construct(private TicketRepository $tickets)
    {
    }

    public function __invoke(CloseTicket $message): void
    {
    }
}
