<?php

use App\Http\Livewire\Tours\Change;
use App\Http\Livewire\Tours\Create;
use App\Http\Livewire\Tours\Overview;
use Illuminate\Support\Facades\Route;

Route::view('/', 'harbour');
Route::get('/tours', Overview::class);
Route::get('/tours/new', Create::class);
Route::get('/tours/{id}', Change::class);
