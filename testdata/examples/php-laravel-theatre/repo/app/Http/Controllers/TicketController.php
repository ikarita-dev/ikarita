<?php

namespace App\Http\Controllers;

use App\Actions\SellTicket;
use App\Models\Show;
use App\Models\Ticket;
use Illuminate\Http\Request;

/**
 * Sells a ticket and takes it back.
 */
class TicketController extends Controller
{
    public function __construct(private SellTicket $sell)
    {
    }

    public function store(Request $request, Show $show)
    {
        return $this->sell->run($show, $request->user());
    }

    public function show(Ticket $ticket)
    {
        foreach ($ticket->show->seats as $seat) {
            $stage = $seat->stage;
        }

        return view('tickets.show', ['ticket' => $ticket, 'stage' => $stage]);
    }

    public function destroy(Ticket $ticket)
    {
        $ticket->log('returned');
        $ticket->delete();

        return back();
    }
}
