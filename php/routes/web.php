<?php

use Illuminate\Support\Facades\Route;
use Negahi\Payamak\Inbox;

Route::middleware('web')->get('/payamak', Inbox::class)->name('payamak.inbox');
