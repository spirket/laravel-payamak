<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Contracts\Provider;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\Result;
use Psr\Log\LoggerInterface;

/**
 * Sends nothing.
 *
 * @internal
 */
final class Fake implements Provider
{
    public function __construct(private readonly LoggerInterface $log, private readonly string $result) {}

    public function send(Delivery $delivery): Result
    {
        $content = $delivery->template === ''
            ? ['text' => $delivery->text]
            : ['template' => $delivery->template, 'vars' => array_column($delivery->params, 'value', 'name')];
        if ($delivery->at !== null) {
            $content['at'] = $delivery->at->format(DATE_ATOM);
        }
        if ($delivery->voice) {
            $content['voice'] = true;
        }
        $this->log->info('PAYAMAK_PROVIDER is fake, so this text message was only written here.', ['to' => $delivery->to] + $content);

        return match ($this->result) {
            'failed' => Result::rejected('PAYAMAK_FAKE_RESULT is failed'),
            'unconfirmed' => Result::unknown('PAYAMAK_FAKE_RESULT is unconfirmed'),
            default => Result::sent((string) $delivery->id),
        };
    }
}
