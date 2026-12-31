<?php

namespace App\Http\Livewire\Tours;

use App\Models\Tour;
use Livewire\Component;

class Overview extends Component
{
    public function render()
    {
        return view('livewire.tours.overview', ['tours' => Tour::with('boat')->get()]);
    }

    public function remove($id)
    {
        Tour::destroy($id);
    }
}
