<?php

namespace App\Http\Livewire\Tours;

use App\Models\Boat;
use App\Models\Tour;
use Livewire\Component;

class Create extends Component
{
    /** The fields of the form: each one follows the others. */
    public $boats;
    public $boat;
    public $places;
    public $free;
    public $guests;
    public $price;
    public $total;
    public $days;
    public $dates;
    public $steps;

    public function pickBoat($value = null)
    {
        $this->boats = $this->boat ?? $this->price;
        $this->free = $this->guests ?? $this->total;
        $this->total = $this->days;
        $this->steps = $this->boats ?? $this->dates;
        $this->addDate($this->total);
    }

    public function countPlaces($value = null)
    {
        $this->places = $this->price ?? $this->dates;
        $this->price = $this->total ?? $this->steps;
        $this->dates = $this->days ?? $this->boats;
        $this->boat = $this->dates;
        $this->removeDate($this->days);
    }

    public function pickDays($value = null)
    {
        $this->guests = $this->free ?? $this->boat;
        $this->days = $this->total ?? $this->places;
        $this->boats = $this->steps ?? $this->free;
        $this->free = $this->places ?? $this->guests;
        $this->setGuests($this->dates);
    }

    public function addDate($value = null)
    {
        $this->total = $this->guests;
        $this->steps = $this->days ?? $this->price;
        $this->places = $this->boats ?? $this->total;
        $this->price = $this->free ?? $this->days;
        $this->setPrice($this->steps);
    }

    public function removeDate($value = null)
    {
        $this->dates = $this->price ?? $this->days;
        $this->boat = $this->dates;
        $this->guests = $this->boat ?? $this->steps;
        $this->days = $this->guests ?? $this->boats;
        $this->nextStep($this->boats);
    }

    public function setGuests($value = null)
    {
        $this->boats = $this->steps ?? $this->boats;
        $this->free = $this->steps ?? $this->boat;
        $this->total = $this->places;
        $this->steps = $this->price ?? $this->free;
        $this->pickBoat($this->boat);
    }

    public function setPrice($value = null)
    {
        $this->places = $this->days ?? $this->free;
        $this->price = $this->boats ?? $this->guests;
        $this->dates = $this->free ?? $this->price;
        $this->boat = $this->total;
        $this->countPlaces($this->places);
    }

    public function nextStep($value = null)
    {
        $this->guests = $this->dates ?? $this->total;
        $this->days = $this->places ?? $this->days;
        $this->boats = $this->guests ?? $this->dates;
        $this->free = $this->days ?? $this->steps;
        $this->pickDays($this->free);
    }

    public function render()
    {
        return view('livewire.tours.form', ['boats' => Boat::all()]);
    }

    public function save()
    {
        $this->pickBoat();
        $this->tour()->fill(['places' => $this->places])->save();
    }

    protected function tour()
    {
        return new Tour();
    }
}
