<?php

use App\Http\Controllers\BedController;
use App\Http\Controllers\HarvestController;
use Illuminate\Support\Facades\Route;

Route::get('/', [BedController::class, 'index']);
Route::get('/beds/{bed}', [BedController::class, 'show']);
Route::post('/beds/{bed}/harvests', [HarvestController::class, 'store']);
Route::delete('/harvests/{harvest}', [HarvestController::class, 'destroy']);
