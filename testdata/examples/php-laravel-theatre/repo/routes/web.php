<?php

use App\Http\Controllers\AccountController;
use App\Http\Controllers\ShowController;
use App\Http\Controllers\TicketController;
use Illuminate\Support\Facades\Route;

Route::get('/', [ShowController::class, 'index']);
Route::get('/shows/{show}', [ShowController::class, 'show']);
Route::put('/shows/{show}/tags', [ShowController::class, 'tags']);
Route::get('/report', [ShowController::class, 'report']);
Route::get('/report/seats', [ShowController::class, 'seats']);
Route::get('/report/with/{table}', [ShowController::class, 'with']);
Route::get('/about', [ShowController::class, 'about']);
Route::post('/shows/{show}/tickets', [TicketController::class, 'store']);
Route::get('/tickets/{ticket}', [TicketController::class, 'show']);
Route::delete('/tickets/{ticket}', [TicketController::class, 'destroy']);
Route::get('/account', [AccountController::class, 'show']);
Route::get('/account/export/{table}', [AccountController::class, 'export']);
