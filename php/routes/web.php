<?php

use Illuminate\Support\Facades\Route;
use Negahi\Payamak\Http\Inbox;

Route::middleware('web')->get('/payamak', Inbox::class)->name('payamak.inbox');
