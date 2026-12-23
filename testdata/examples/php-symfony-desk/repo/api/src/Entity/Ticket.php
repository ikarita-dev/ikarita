<?php

namespace App\Entity;

use App\Repository\TicketRepository;
use Doctrine\ORM\Mapping as ORM;

/**
 * One question of a customer, from the first message to the answer.
 */
#[ORM\Entity(repositoryClass: TicketRepository::class)]
class Ticket
{
    #[ORM\ManyToOne(targetEntity: Agent::class)]
    private ?Agent $agent = null;
}
