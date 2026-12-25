<?php

namespace App\Actions;

use App\Models\Show;
use App\Models\Ticket;
use App\Models\User;

/**
 * Sells one seat of a show to one person.
 */
final class SellTicket
{
    public function run(Show $show, User $user): Ticket
    {
        $seat = $show->seats()->where('free', true)->firstOrFail();
        $seat->update(['free' => false]);

        $ticket = new Ticket(['seat_id' => $seat->id]);
        $user->tickets()->save($ticket);
        $ticket->log('sold');

        return $ticket;
    }
}
