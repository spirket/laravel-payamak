<?php

namespace Negahi\Payamak\Facades;

use Illuminate\Support\Facades\Facade;
use Negahi\Payamak\PayamakManager;

/**
 * @method static \Negahi\Payamak\PendingMessage to(string ...$numbers)
 * @method static \Negahi\Payamak\PayamakManager extend(string $name, \Closure $make)
 * @method static \Negahi\Payamak\PayamakManager accountsUsing(\Closure $find)
 * @method static \Negahi\Payamak\PayamakManager findTemplatesUsing(\Closure $find)
 * @method static \Negahi\Payamak\DeliveryStatus status(\Negahi\Payamak\Receipt $receipt)
 * @method static \Negahi\Payamak\Balance credit(string $provider)
 * @method static list<\Negahi\Payamak\ProviderCredit> credits()
 * @method static list<\Negahi\Payamak\ReceivedMessage> received(string $provider)
 * @method static \Negahi\Payamak\Testing\PayamakFake fake()
 *
 * @see PayamakManager
 */
final class Payamak extends Facade
{
    protected static function getFacadeAccessor(): string
    {
        return PayamakManager::class;
    }
}
