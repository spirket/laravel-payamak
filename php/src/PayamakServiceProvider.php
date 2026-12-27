<?php

namespace Negahi\Payamak;

use Illuminate\Console\Scheduling\Schedule;
use Illuminate\Notifications\ChannelManager;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\ServiceProvider;
use Negahi\Payamak\Console\CreditCommand;

/** Installs the package. Laravel finds it by itself. */
final class PayamakServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->mergeConfigFrom(dirname(__DIR__).'/config/payamak.php', 'payamak');
        $this->app->singleton(PayamakManager::class);

        Notification::resolved(function (ChannelManager $channels): void {
            $channels->extend('payamak', fn ($app): PayamakChannel => $app->make(PayamakChannel::class));
        });
    }

    public function boot(): void
    {
        $root = dirname(__DIR__);
        $this->loadMigrationsFrom("$root/database/migrations");
        $this->loadViewsFrom("$root/resources/views", 'payamak');
        if ($this->app->make('config')->get('payamak.inbox') ?? $this->app->environment('local')) {
            $this->loadRoutesFrom("$root/routes/web.php");
        }

        if ($this->app->runningInConsole()) {
            $this->commands([CreditCommand::class]);
            $this->callAfterResolving(Schedule::class, function (Schedule $schedule): void {
                if (array_filter(array_column((array) $this->app->make('config')->get('payamak.accounts'), 'low_credit')) !== []) {
                    $schedule->command('payamak:credit --alert')->hourly()->withoutOverlapping();
                }
            });
            $this->publishes(["$root/config/payamak.php" => $this->app->configPath('payamak.php')], 'payamak-config');
        }
    }
}
