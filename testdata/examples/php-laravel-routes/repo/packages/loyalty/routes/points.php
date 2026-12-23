<?php

use Acme\Loyalty\PointsController;
use Illuminate\Support\Facades\Route;

Route::get('/points/{customer}', [PointsController::class, 'show']);
