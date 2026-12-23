<?php

use App\Http\Controllers\Admin;
use App\Http\Controllers\CakeController;
use App\Http\Controllers\OrderController;
use App\Http\Controllers\PayController;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Route;
use Laravel\Fortify\Http\Controllers\LoginController;

Route::get('/', fn () => view('home'));
Route::view('/about', 'pages.about');
Route::inertia('/team', 'Team');
Route::redirect('/shop', '/cakes');

Route::resource('cakes', CakeController::class);
Route::resource('orders', OrderController::class)->only(['index', 'show']);
Route::resource('orders.line-items', OrderController::class)
    ->only('destroy')->shallow();
Route::match(['get', 'post'], '/pay/{order:number}/{step?}', PayController::class);

Route::prefix('admin')->middleware('auth')->group(function () {
    Route::controller(Admin\OrderController::class)->group(function () {
        Route::get('orders', 'index');
        Route::patch('orders/{order}', 'update');
    });
    Route::singleton('oven', Admin\OvenController::class);
});

if (app()->isLocal()) {
    Route::any('/debug', [PayController::class, 'debug']);
}

Route::get(config('shop.path').'/map', [CakeController::class, 'map']);
Route::get('/login', [LoginController::class, 'create']);
Auth::routes();
Route::fallback([CakeController::class, 'missing']);
