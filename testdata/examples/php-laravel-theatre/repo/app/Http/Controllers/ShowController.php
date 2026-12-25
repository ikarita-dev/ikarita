<?php

namespace App\Http\Controllers;

use App\Models\Seat;
use App\Models\Show;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;

/**
 * Shows the programme of the theatre.
 */
class ShowController extends Controller
{
    public function index()
    {
        $shows = Show::query()
            ->onSale()
            ->whereHas('seats', fn (Builder $seats) => $seats->where('free', true))
            ->paginate(20);

        return view('shows.index', ['shows' => $shows, 'title' => setting('title')]);
    }

    public function show(Show $show)
    {
        $show->load(['stage', 'tags']);

        return view('shows.show', ['show' => $show]);
    }

    public function tags(Request $request, Show $show)
    {
        $show->tags()->sync($request->input('tags'));

        return back();
    }

    public function report()
    {
        return DB::table('ticket_sales as t')->join('shows', 'shows.id', '=', 't.show_id')->get();
    }

    public function seats()
    {
        $sold = DB::table('tickets')->select('seat_id');

        return Seat::query()
            ->leftJoin('halls as h', 'h.id', '=', 'seats.stage_id')
            ->joinSub($sold, 'sold', 'sold.seat_id', '=', 'seats.id')
            ->get();
    }

    public function with(string $table)
    {
        return Show::with(['tags', 'seats' => fn ($seats) => $seats->join('prices', 'prices.id', '=', 'seats.price_id')])
            ->join($table, "$table.show_id", '=', 'shows.id')
            ->get();
    }

    public function about()
    {
        return view('about');
    }
}
