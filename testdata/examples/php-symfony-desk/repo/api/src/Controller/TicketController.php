<?php

namespace App\Controller;

use App\Message\CloseTicket;
use App\Repository\TicketRepository;
use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\Messenger\MessageBusInterface;
use Symfony\Component\Routing\Attribute\Route;

/**
 * Shows the tickets to the agents.
 */
final class TicketController extends AbstractController
{
    public function __construct(private TicketRepository $tickets, private MessageBusInterface $bus)
    {
    }

    #[Route('/tickets/{id}/close', methods: ['POST'])]
    public function close(int $id): Response
    {
        $this->bus->dispatch(new CloseTicket($id));

        return $this->render('ticket/show.html.twig');
    }
}
