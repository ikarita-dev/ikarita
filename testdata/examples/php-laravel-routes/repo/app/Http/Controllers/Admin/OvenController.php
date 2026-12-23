<?php

namespace App\Http\Controllers\Admin;

use App\Http\Controllers\Controller;

class OvenController extends Controller
{
    public function show()
    {
        return ['heat' => 180];
    }

    public function edit()
    {
        return [];
    }

    public function update()
    {
        return [];
    }

    public function open(string $oven)
    {
        return [];
    }
}
