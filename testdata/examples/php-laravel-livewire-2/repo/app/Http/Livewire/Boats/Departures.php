<?php

namespace App\Http\Livewire\Boats;

use App\Models\Boat;
use Livewire\Component;

class Departures extends Component
{
    public function render()
    {
        return view('livewire.boats.departures', ['boats' => Boat::orderBy('name')->get()]);
    }

    public function cancel($id)
    {
        Boat::where('id', $id)->delete();
    }
}
