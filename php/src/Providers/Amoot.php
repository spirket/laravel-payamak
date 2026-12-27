<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Balance;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\DeliveryStatus;
use Negahi\Payamak\Failure;
use Negahi\Payamak\ReceivedMessage;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * @see https://hub.amootsoft.com/payamak/docs/
 */
final class Amoot extends HttpProvider
{
    public const NAME = 'amoot';

    public const URL = 'https://portal.amootsms.com/rest';

    public const NUMERIC_TEMPLATES = true;

    public const POSITIONAL = true;

    /** The documentation has no limit. */
    public const AT_ONCE = 100;

    protected const FAILURES = [
        'NotEnoughCredit' => Failure::NoCredit, 'UserNameOrPassword_Invalid' => Failure::InvalidKey,
    ];

    protected function texts(array $deliveries): array
    {
        return $this->call($deliveries, '/SendSimple', [
            // A time in the past sends the message now. This one is the documentation's.
            'SendDateTime' => '2020-01-01 12:00:00',
            'SMSMessageText' => $deliveries[0]->text,
            'LineNumber' => $this->account['sender'],
            'Mobiles' => implode(',', array_map(static fn (string $number): string => substr($number, 1), self::numbers($deliveries))),
        ]);
    }

    protected function template(Delivery $delivery): Result
    {
        $values = implode(',', array_column($delivery->params, 'value'));
        if (substr_count($values, ',') >= max(count($delivery->params), 1)) {
            return Result::rejected('a value of the template has a comma, which separates the values here');
        }
        $form = ['Mobile' => substr($delivery->to, 1), 'PatternCodeID' => $delivery->template, 'PatternValues' => $values];

        return in_array($this->account['sender'], ['', 'public'], true)
            ? $this->call([$delivery], '/SendWithPattern', $form)[0]
            : $this->call([$delivery], '/SendWithPatternOWN', [...$form, 'LineNumber' => $this->account['sender']])[0];
    }

    public function status(string $id): DeliveryStatus|Result
    {
        $answer = $this->ask('/GetDelivery', ['MessageID' => $id]);
        if ($answer instanceof Result) {
            return $answer;
        }

        // The documentation has no list of these codes. This one is from https://github.com/datamweb/sms-rocket.
        return match (self::scalar($answer['data']['deliverytype'] ?? null)) {
            '400', '900' => DeliveryStatus::Pending,
            '0', '8', '200', '501', '502' => DeliveryStatus::Sent,
            '1' => DeliveryStatus::Delivered,
            '2' => DeliveryStatus::Undelivered,
            '35' => DeliveryStatus::Blocked,
            '3', '16', '300', '950', '951', '952' => DeliveryStatus::Failed,
            default => DeliveryStatus::Unknown,
        };
    }

    public function credit(): Balance|Result
    {
        $answer = $this->ask('/AccountStatus');

        return $answer instanceof Result ? $answer : self::balance($answer['remaindcredit'] ?? null, 'rial');
    }

    /** @return list<ReceivedMessage>|Result */
    public function received(): array|Result
    {
        $answer = $this->ask('/RecieveNewMessages', ['Count' => '100']);

        return $answer instanceof Result ? $answer : self::messages($answer['data'] ?? null, [
            'id' => 'receivemessageid', 'from' => 'mobile', 'to' => 'linenumber', 'text' => 'smsmessagetext', 'at' => 'recievedatetime',
        ]);
    }

    /**
     * @param  array<string, string>  $form
     * @return array<mixed>|Result
     */
    private function ask(string $path, array $form = []): array|Result
    {
        $answer = $this->post($path, $form, ['Authorization' => $this->account['key']], form: true);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $state = self::scalar($body['status'] ?? null);

        return match ($state) {
            'Success' => $body,
            '' => self::fromStatus($status),
            default => self::reject("the answer's status is $state", $state),
        };
    }

    /**
     * @param  non-empty-list<Delivery>  $deliveries
     * @param  array<string, string>  $form
     * @return non-empty-list<Result>
     */
    private function call(array $deliveries, string $path, array $form): array
    {
        $answer = $this->post($path, $form, ['Authorization' => $this->account['key']], form: true);
        if ($answer instanceof Result) {
            return self::forAll($deliveries, $answer);
        }
        [$status, $body] = $answer;
        // Text gets a list, and a template gets one message.
        $messages = isset($body['data']['messageid']) || isset($body['data']['status']) ? [$body['data']] : $body['data'] ?? [];

        return array_map(static function (Delivery $delivery) use ($deliveries, $messages, $body, $status): Result {
            $message = self::entryOf($deliveries, $messages, 'mobile', substr($delivery->to, 1));
            $id = self::scalar($message['messageid'] ?? null);
            $state = self::scalar($body['status'] ?? null);
            if ($state === 'Success') {
                $state = self::scalar($message['status'] ?? null) ?: $state;
            }

            return match (true) {
                $state === 'Success' && $id !== '' => Result::sent($id),
                $state === 'Success', $state === '' => self::fromStatus($status),
                $status >= 500 => Result::unknown(self::answered($state, $status)),
                default => self::reject("the message's status is $state", $state),
            };
        }, $deliveries);
    }
}
