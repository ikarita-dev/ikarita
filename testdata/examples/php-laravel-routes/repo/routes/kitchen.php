<?php

use App\Http\Controllers\Admin\OvenController;
use Illuminate\Support\Facades\Route;

Route::post('oven/{oven}/open', [OvenController::class, 'open']);
