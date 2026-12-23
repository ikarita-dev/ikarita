<?php

namespace App\Http\Controllers;

use App\Models\Cake;
use Inertia\Inertia;

/**
 * Shows the cakes of the bakery and changes them.
 */
class CakeController extends Controller
{
    public function index()
    {
        return Inertia::render('Cakes/Index', ['cakes' => Cake::all()]);
    }

    public function create()
    {
        return view('cakes.form');
    }

    public function store()
    {
        return redirect('/cakes');
    }

    public function show(Cake $cake)
    {
        return view($cake->old ? 'cakes.old' : 'cakes.show', ['cake' => $cake]);
    }

    public function edit(Cake $cake)
    {
        return view()->make('cakes.form');
    }

    public function update(Cake $cake)
    {
        $page = 'cakes.'.$cake->kind;

        return view($page);
    }

    public function destroy(Cake $cake)
    {
        return response()->view('cakes.gone', [], 410);
    }

    public function map()
    {
        return view('package::map');
    }

    public function missing()
    {
        return response('No cake here.', 404);
    }
}
