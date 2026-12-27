<?php

namespace Negahi\Payamak;

use Illuminate\Console\Scheduling\Schedule;
use Illuminate\Notifications\ChannelManager;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\ServiceProvider;
use Negahi\Payamak\Console\CreditCommand;

/** Installs the package. Laravel finds it by itself. It adds no table, route, or view: those come only with vendor:publish. */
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
        if ($this->app->runningInConsole()) {
            $root = dirname(__DIR__);
            $this->commands([CreditCommand::class]);
            $this->callAfterResolving(Schedule::class, function (Schedule $schedule): void {
                if ($this->app->make(PayamakManager::class)->checksCredit()) {
                    $schedule->command('payamak:credit --alert')->hourly()->withoutOverlapping();
                }
            });
            $this->publishes(["$root/config/payamak.php" => $this->app->configPath('payamak.php')], 'payamak-config');
            $this->publishes(["$root/database/migrations" => $this->app->databasePath('migrations')], 'payamak-migrations');
            $this->publishes(["$root/resources/views" => $this->app->resourcePath('views/vendor/payamak')], 'payamak-views');
        }
    }
}
