<?php

namespace App\Http\Controllers;

use App\Models\Bed;

/**
 * Shows the beds of the garden.
 */
class BedController
{
    public function index()
    {
        return view('beds.index', ['beds' => Bed::query()->orderBy('number')->get()]);
    }

    public function show(Bed $bed)
    {
        return view('beds.show', ['bed' => $bed]);
    }
}
