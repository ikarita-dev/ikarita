<?php

namespace App\Http\Controllers;

use App\Models\Harvest;
use Illuminate\Http\Request;

/**
 * Writes down what a person took home.
 */
class HarvestController
{
    public function store(Request $request, string $bed)
    {
        Harvest::create(['bed_id' => $bed, 'grams' => $request->integer('grams')]);

        return back();
    }

    public function destroy(Harvest $harvest)
    {
        $harvest->delete();

        return back();
    }
}
