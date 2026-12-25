<?php

namespace App\Http\Controllers;

use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\DB;

/**
 * Shows a person their tickets.
 */
class AccountController extends Controller
{
    public function show()
    {
        $tickets = Auth::user()->tickets()->latest()->get();

        return view('account', ['tickets' => $tickets]);
    }

    public function export(string $table)
    {
        return DB::table($table)->get();
    }
}
