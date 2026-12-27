<?php

namespace Negahi\Payamak\Tests;

use Negahi\Payamak\PayamakServiceProvider;
use Orchestra\Testbench\TestCase as Testbench;

abstract class TestCase extends Testbench
{
    protected function getPackageProviders($app): array
    {
        return [PayamakServiceProvider::class];
    }

    protected function defineEnvironment($app): void
    {
        $app['config']->set('app.key', 'base64:'.base64_encode(str_repeat('a', 32)));
        $app['config']->set('database.default', 'testing');
    }

    /** The package loads no migrations, so the tests run them as an application that published them. */
    protected function defineDatabaseMigrations(): void
    {
        $this->loadMigrationsFrom(dirname(__DIR__).'/database/migrations');
    }

    /** @param array<string, mixed> $settings */
    protected function settings(array $settings): void
    {
        foreach ($settings as $name => $value) {
            config(["payamak.$name" => $value]);
        }
    }
}
