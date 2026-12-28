<?php

namespace Negahi\Payamak\Providers;

use Closure;
use DateTimeImmutable;
use DateTimeZone;
use Exception;
use GuzzleHttp\Exception\ConnectException;
use GuzzleHttp\Exception\NetworkTimeoutException;
use GuzzleHttp\Exception\ResponseTimeoutException;
use GuzzleHttp\Exception\TransferException;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Http\Client\Factory;
use Illuminate\Http\Client\PendingRequest;
use Illuminate\Http\Client\Response;
use Negahi\Payamak\Balance;
use Negahi\Payamak\Contracts\Provider;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\DeliveryStatus;
use Negahi\Payamak\Exceptions\InvalidMessage;
use Negahi\Payamak\Failure;
use Negahi\Payamak\Number;
use Negahi\Payamak\Outcome;
use Negahi\Payamak\ReceivedMessage;
use Negahi\Payamak\Result;
use Negahi\Payamak\Settings;
use Throwable;

/** @internal */
abstract class HttpProvider implements Provider
{
    public const NAME = '';

    public const URL = '';

    /** The address for calls, when it isn't URL. */
    public const CALL_URL = '';

    /** The end of the name of the variable that has the key. */
    public const KEY = 'API_KEY';

    public const USERNAME = false;

    public const NUMERIC_SENDER = false;

    public const NEEDS_SENDER = true;

    /** Whether the provider sends text, and not only templates. */
    public const TEXTS = true;

    public const TEMPLATES = true;

    public const NUMERIC_TEMPLATES = false;

    /** Whether templates need the sender too. */
    public const TEMPLATES_NEED_SENDER = false;

    /** Whether the provider gets a template's values by their order, without names. */
    public const POSITIONAL = false;

    /** Whether text can wait at the provider until the delivery's time. */
    public const SCHEDULES = false;

    /** How many numbers texts() takes in one request. */
    public const AT_ONCE = 1;

    public const CALLS = false;

    /** Whether a call can read a template. */
    public const CALLS_WITH_TEMPLATES = false;

    /** Whether a call reads only a code, and no other text. */
    public const CALLS_READ_CODES = false;

    /**
     * The kinds of failure that the provider's codes mean. The other codes are Failure::Rejected. These are HTTP's, for the
     * providers that have no codes of their own.
     *
     * @var array<int|string, Failure>
     */
    protected const FAILURES = [401 => Failure::InvalidKey, 429 => Failure::RateLimited, 503 => Failure::Unreachable];

    /** libcurl's codes for a name that wasn't found, a refused connection, and a failed handshake. */
    private const NEVER_CONNECTED = [5, 6, 7, 35, 60];

    /** Tehran has had no daylight saving time since 2022. */
    protected const TEHRAN = '+03:30';

    private const TIMED_OUT = 28;

    private const NO_CONNECTION = "couldn't connect to the provider";

    private const NO_ANSWER_IN_TIME = "the provider didn't answer in time";

    private const BROKEN_CONNECTION = 'the connection broke before the provider answered';

    protected string $url;

    /** @param array{username: string, key: string, sender: string, url: string} $account */
    final public function __construct(
        private readonly Factory $http,
        protected readonly array $account,
        private readonly float $timeout,
    ) {
        $this->url = $account['url'] ?: static::URL;
    }

    /** Sends one text. A provider has this or texts(). */
    protected function text(Delivery $delivery): Result
    {
        return $this->texts([$delivery])[0];
    }

    /**
     * Sends one text to up to AT_ONCE numbers in one request, and returns a result for each. A provider has none when it
     * can't, or when it has one ID for all of them, which no delivery report can be asked with.
     *
     * @param  non-empty-list<Delivery>  $deliveries
     * @return non-empty-list<Result>
     */
    protected function texts(array $deliveries): array
    {
        return array_map($this->text(...), $deliveries);
    }

    abstract protected function template(Delivery $delivery): Result;

    /** Makes a voice call. */
    protected function voice(Delivery $delivery): Result
    {
        return Result::rejected(static::NAME.' has no voice calls');
    }

    /**
     * Asks what became of a message. It is null when the provider can't tell, or its documentation doesn't say what the
     * answer means. So are credit() and received().
     */
    public function status(string $id): DeliveryStatus|Result|null
    {
        return null;
    }

    public function credit(): Balance|Result|null
    {
        return null;
    }

    /** @return list<ReceivedMessage>|Result|null */
    public function received(): array|Result|null
    {
        return null;
    }

    /** Says why the provider can't keep this message until its time. */
    final public static function cannotWait(Delivery $delivery): ?string
    {
        return match (true) {
            ! static::SCHEDULES => static::NAME." can't send at a later time",
            $delivery->template !== '' => static::NAME." can't send a template at a later time, so give the template a text for it",
            default => null,
        };
    }

    /** Says why the provider can't make this call. */
    final public static function cannotCall(Delivery $delivery): ?string
    {
        $isTemplate = $delivery->template !== '';

        return match (true) {
            ! static::CALLS => static::NAME.' has no voice calls',
            ! $isTemplate && ! static::TEXTS => static::NAME.' sends only templates',
            $isTemplate && ! static::CALLS_WITH_TEMPLATES => static::NAME." can't read a template in a call, so give the template a text for it",
            ! $isTemplate && static::CALLS_READ_CODES && ! Settings::isNumber($delivery->text) => static::NAME.' reads only a code in a call, so the text must have only digits',
            default => null,
        };
    }

    /** Asks what became of a message whose answer is missing. */
    protected function confirm(Delivery $delivery): Result
    {
        return Result::unknown('');
    }

    final public function send(Delivery $delivery): Result
    {
        $isTemplate = $delivery->template !== '';
        if (! $isTemplate && ! static::TEXTS) {
            return Result::rejected(static::NAME.' sends only templates');
        }
        if (! $delivery->voice && $this->account['sender'] === '' && ($isTemplate ? static::TEMPLATES_NEED_SENDER : static::NEEDS_SENDER)) {
            return Result::rejected(strtoupper(static::NAME)."_SENDER isn't set");
        }

        if ($delivery->voice && static::CALL_URL !== '' && $this->account['url'] === '') {
            $this->url = static::CALL_URL;
        }
        $result = match (true) {
            $delivery->voice => $this->voice($delivery),
            $isTemplate => $this->template($delivery),
            default => $this->text($delivery),
        };
        if ($result->outcome !== Outcome::Unknown) {
            return $result;
        }
        $confirmed = $this->confirm($delivery);

        return $confirmed->outcome === Outcome::Unknown ? $result : $confirmed;
    }

    /**
     * Sends one text to up to AT_ONCE numbers.
     *
     * @param  non-empty-list<Delivery>  $deliveries
     * @return non-empty-list<Result>
     */
    final public function sendMany(array $deliveries): array
    {
        if (count($deliveries) === 1 || (static::NEEDS_SENDER && $this->account['sender'] === '')) {
            return array_map($this->send(...), $deliveries);
        }
        $results = $this->texts($deliveries);
        $outcomes = array_column($results, 'outcome');
        if (! in_array(false, array_map(static fn (Outcome $outcome): bool => $outcome === Outcome::Refused, $outcomes), true)) {
            // One wrong number can make a provider refuse the whole request.
            return array_map($this->send(...), $deliveries);
        }
        foreach ($results as $i => $result) {
            if ($result->outcome !== Outcome::Unknown) {
                continue;
            }
            $confirmed = $this->confirm($deliveries[$i]);
            if ($confirmed->outcome === Outcome::Unknown) {
                break;
            }
            $results[$i] = $confirmed;
        }

        return $results;
    }

    /**
     * The result of each message in a request that has one answer.
     *
     * @param  non-empty-list<Delivery>  $deliveries
     * @return non-empty-list<Result>
     */
    protected static function forAll(array $deliveries, Result $result): array
    {
        return array_map(static fn (): Result => $result, $deliveries);
    }

    /**
     * Finds the entry of an answer that is about a message. The only message of a request gets the first entry.
     *
     * @param  non-empty-list<Delivery>  $deliveries
     * @param  string  $name  The entry's value that ends with $value when it is the message's.
     * @return array<mixed>
     */
    protected static function entryOf(array $deliveries, mixed $entries, string $name, string $value): array
    {
        foreach (is_array($entries) ? $entries : [] as $entry) {
            if (is_array($entry) && (count($deliveries) === 1 || str_ends_with(self::scalar($entry[$name] ?? null), $value))) {
                return $entry;
            }
        }

        return [];
    }

    /**
     * @param  non-empty-list<Delivery>  $deliveries
     * @return non-empty-list<string>
     */
    protected static function numbers(array $deliveries): array
    {
        return array_map(static fn (Delivery $delivery): string => $delivery->to, $deliveries);
    }

    /**
     * What the answer to a repeated request means for the message. The provider can refuse the second request and still
     * have sent the first.
     */
    protected static function repeated(Result $result): Result
    {
        return $result->outcome === Outcome::Rejected ? Result::unknown($result->reason) : $result;
    }

    /**
     * Returns the answer's status and its JSON with lowercase names, or what it means that there is no such answer.
     *
     * @param  array<string, mixed>  $body
     * @param  array<string, string>  $headers
     * @return array{int, array<mixed>}|Result
     */
    protected function post(string $path, array $body, array $headers = [], bool $form = false): array|Result
    {
        return $this->request(fn (PendingRequest $request) => $request
            ->when($form, static fn (PendingRequest $request) => $request->asForm())
            ->when(! $form && $body === [], static fn (PendingRequest $request) => $request->withBody('{}'))
            ->post($this->url.$path, $body), $headers);
    }

    /**
     * @param  array<string, string>  $query
     * @param  array<string, string>  $headers
     * @return array{int, array<mixed>}|Result
     */
    protected function get(string $path, array $query = [], array $headers = []): array|Result
    {
        return $this->request(fn (PendingRequest $request) => $request->get($this->url.$path, $query ?: null), $headers);
    }

    /** @return array{Authorization: string} */
    protected function basicAuth(): array
    {
        return ['Authorization' => 'Basic '.base64_encode($this->account['username'].':'.$this->account['key'])];
    }

    /** A template's values by their names, as an object even when it is empty. */
    protected static function named(Delivery $delivery): object
    {
        return (object) array_column($delivery->params, 'value', 'name');
    }

    /**
     * @param  Closure(PendingRequest): Response  $send
     * @param  array<string, string>  $headers
     * @return array{int, array<mixed>}|Result
     */
    private function request(Closure $send, array $headers): array|Result
    {
        $response = $this->exchange($send, $headers);
        if ($response instanceof Result) {
            return $response;
        }
        $answer = json_decode($response->body(), true, 64, JSON_BIGINT_AS_STRING);

        return is_array($answer) ? [$response->status(), self::lowercase($answer)] : self::fromStatus($response->status());
    }

    /**
     * Makes a request, or returns what it means that there is no answer.
     *
     * @param  Closure(PendingRequest): Response  $send
     * @param  array<string, string>  $headers
     */
    protected function exchange(Closure $send, array $headers = []): Response|Result
    {
        try {
            // Each request has its own connection. On one that it keeps, libcurl repeats a request by itself when the server
            // closes it without an answer, and the person could get the text twice.
            return $send($this->http->acceptJson()
                ->withHeaders($headers)
                ->withOptions(['timeout' => $this->timeout, 'connect_timeout' => $this->timeout, 'allow_redirects' => false]));
        } catch (ConnectionException|TransferException $e) {
            return self::fromException($e);
        }
    }

    /** The exception's own message can have the key, so it isn't in the reason. */
    private static function fromException(Throwable $e): Result
    {
        $cause = $e instanceof ConnectionException ? $e->getPrevious() : $e;
        // Guzzle 7 has libcurl's code and times, and Guzzle 8 has a class for each kind of failure.
        $context = $cause !== null && method_exists($cause, 'getHandlerContext') ? $cause->getHandlerContext() : null;
        if ($context === null) {
            return match (true) {
                $cause instanceof ConnectException => Result::rejected(self::NO_CONNECTION, Failure::Unreachable),
                $cause instanceof NetworkTimeoutException, $cause instanceof ResponseTimeoutException => Result::unknown(self::NO_ANSWER_IN_TIME),
                default => Result::unknown(self::BROKEN_CONNECTION),
            };
        }
        $code = $context['errno'] ?? null;

        // Nothing was sent before this time, and it is 0 when the connection was never ready.
        $neverReady = isset($context['pretransfer_time']) && (float) $context['pretransfer_time'] === 0.0;
        if ($neverReady || in_array($code, self::NEVER_CONNECTED, true)) {
            return Result::rejected(self::NO_CONNECTION, Failure::Unreachable);
        }

        return Result::unknown($code === self::TIMED_OUT ? self::NO_ANSWER_IN_TIME : self::BROKEN_CONNECTION);
    }

    /** What an answer means when only its status can be read. */
    protected static function fromStatus(int $status): Result
    {
        $reason = "the provider answered with HTTP $status";

        return match (true) {
            $status < 300 => Result::unknown("$reason and something that this package can't read"),
            $status === 408, $status >= 500 && $status !== 503 => Result::unknown($reason),
            default => Result::rejected($reason, self::FAILURES[$status] ?? Failure::Rejected),
        };
    }

    /** A message that the provider certainly didn't send, with what its first known code means. */
    protected static function reject(string $reason, int|string ...$codes): Result
    {
        foreach ($codes as $code) {
            if (isset(static::FAILURES[$code])) {
                return Result::rejected($reason, static::FAILURES[$code]);
            }
        }

        return Result::rejected($reason);
    }

    /**
     * Reads an amount and leaves out its fraction. Without an amount, the answer can't be read. It moves the point in the
     * text, because a float isn't exact.
     *
     * @param  string  $unit  "toman" becomes rials.
     */
    protected static function balance(mixed $amount, string $unit): Balance|Result
    {
        if (! preg_match('/^(-?\d{1,17})(?:\.(\d+))?$/D', trim(self::scalar($amount)), $match)) {
            return self::fromStatus(200);
        }

        return $unit === 'toman'
            ? new Balance((int) ($match[1].($match[2] ?? '0')[0]), 'rial')
            : new Balance((int) $match[1], $unit);
    }

    /**
     * Makes messages of what a provider says. Some providers give a message only once, so nothing here fails.
     *
     * @param  array{id?: string, from: string, to: string, text: string, at: string}  $names  What the provider calls each value, in lowercase.
     * @return list<ReceivedMessage>
     */
    protected static function messages(mixed $items, array $names): array
    {
        $messages = [];
        foreach (is_array($items) ? $items : [] as $item) {
            $value = static fn (string $name): string => is_array($item) ? self::scalar($item[$names[$name] ?? ''] ?? null) : '';
            try {
                $from = Number::normalize($value('from'));
            } catch (InvalidMessage) {
                $from = $value('from');
            }
            $messages[] = new ReceivedMessage($from, $value('text'), $value('to'), self::moment($value('at')), $value('id'));
        }

        return $messages;
    }

    /** Reads a Unix time or a date. A date without a zone is in Tehran's time. */
    private static function moment(string $text): ?DateTimeImmutable
    {
        if (! preg_match('/^(\d+|\d{4}-\d\d-\d\d[T ]\d.*)$/D', $text)) {
            return null;
        }
        try {
            return new DateTimeImmutable(ctype_digit($text) ? "@$text" : $text, new DateTimeZone(self::TEHRAN));
        } catch (Exception) {
            return null;
        }
    }

    /** Describes a provider's own message and code. */
    protected static function answered(mixed $message, int $code): string
    {
        $message = trim((string) preg_replace('/\s+/u', ' ', self::scalar($message)));
        if (mb_strlen($message) > 200) {
            $message = mb_substr($message, 0, 200).'…';
        }

        return $message === '' ? "code $code" : "$message (code $code)";
    }

    /** Reads a string or a number, because the providers mix them. */
    protected static function scalar(mixed $value): string
    {
        return is_string($value) || is_int($value) || is_float($value) ? (string) $value : '';
    }

    /**
     * @param  array<mixed>  $values
     * @return array<mixed>
     */
    private static function lowercase(array $values): array
    {
        $lower = [];
        foreach ($values as $name => $value) {
            $lower[is_string($name) ? strtolower($name) : $name] = is_array($value) ? self::lowercase($value) : $value;
        }

        return $lower;
    }
}
