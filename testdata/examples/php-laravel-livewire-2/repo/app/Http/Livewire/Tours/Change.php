<?php

namespace App\Http\Livewire\Tours;

use App\Models\Tour;

class Change extends Create
{
    public $tour;

    public function mount($id)
    {
        $this->tour = Tour::findOrFail($id);
        $this->boat = $this->tour->boat;
        $this->places = $this->boat;
        $this->countPlaces();
    }

    protected function tour()
    {
        return $this->tour;
    }
}
