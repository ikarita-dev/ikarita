<?php

namespace App\Http\Controllers;

use App\Models\Harvest;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;

/**
 * Writes down what a person took home.
 */
class HarvestController
{
    public function store(Request $request, string $bed)
    {
        Harvest::create(['bed_id' => $bed, 'grams' => $request->integer('grams')]);
        DB::table('news')->insert(['text' => 'A new harvest']);

        return back();
    }

    public function destroy(Harvest $harvest)
    {
        abort_if($harvest->grams > 5000, 403);
        $harvest->delete();

        return back();
    }
}
