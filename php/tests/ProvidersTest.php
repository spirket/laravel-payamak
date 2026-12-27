<?php

namespace Negahi\Payamak\Tests;

use DateTimeImmutable;
use GuzzleHttp\Exception\ConnectException;
use GuzzleHttp\Exception\NetworkTimeoutException;
use GuzzleHttp\Promise\Create;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Http;
use Negahi\Payamak\Attempt;
use Negahi\Payamak\Exceptions\InvalidMessage;
use Negahi\Payamak\Exceptions\RequestFailed;
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;
use Negahi\Payamak\Failure;
use Negahi\Payamak\Message;
use Negahi\Payamak\Number;
use Negahi\Payamak\PayamakManager;
use Negahi\Payamak\Receipt;
use Negahi\Payamak\ReceivedMessage;
use Negahi\Payamak\Settings;
use PHPUnit\Framework\Attributes\DataProvider;
use Throwable;

/** Tests testdata/cases.json, which the Go and Rust packages test too. */
final class ProvidersTest extends TestCase
{
    /** @return array<string, mixed> */
    private static function contract(): array
    {
        return json_decode((string) file_get_contents(dirname(__DIR__, 2).'/testdata/cases.json'), true, 64, JSON_THROW_ON_ERROR);
    }

    /** @return iterable<string, array{array<string, mixed>}> */
    public static function cases(): iterable
    {
        foreach (self::contract()['cases'] as $case) {
            yield $case['name'] => [$case];
        }
    }

    /** @param array<string, mixed> $case */
    #[DataProvider('cases')]
    public function test_providers_and_failover(array $case): void
    {
        $contract = self::contract();
        $this->settings([
            'accounts' => $contract['accounts'],
            'templates' => $contract['templates'],
            'provider' => $case['providers'][0],
            'failover' => implode(', ', array_slice($case['providers'], 1)),
        ]);
        $unreachable = array_map(static fn (string $name): string => Settings::PROVIDERS[$name]::URL, $case['unreachable'] ?? []);
        $next = 0;
        Http::fake(function (Request $request) use ($case, $unreachable, &$next) {
            foreach ($unreachable as $url) {
                if (str_starts_with($request->url(), $url)) {
                    return Create::rejectionFor(self::failure($request, 7));
                }
            }
            $exchange = $case['exchanges'][$next++] ?? $this->fail('One request too many: '.$request->url());
            [$url, $query] = [...explode('?', $request->url(), 2), ''];
            parse_str($query, $query);
            $this->assertSame($exchange['method'] ?? 'POST', $request->method());
            $this->assertSame($exchange['url'], $url);
            $this->assertEquals($exchange['query'] ?? [], $query);
            foreach ($exchange['headers'] ?? [] as $name => $value) {
                $this->assertSame([$value], $request->header($name));
            }
            if (($exchange['json'] ?? null) === []) {
                $this->assertSame('{}', $request->body());
            } elseif (isset($exchange['json'])) {
                $this->assertSame(self::sorted($exchange['json']), self::sorted(json_decode($request->body(), true)));
            } else {
                parse_str($request->body(), $form);
                $this->assertEquals($exchange['form'] ?? [], $form);
            }
            if ($exchange['lost'] ?? false) {
                return Create::rejectionFor(self::failure($request, 28));
            }

            return Http::response($exchange['body'], $exchange['status']);
        });

        if (isset($case['ask'])) {
            $this->assertSame($case['result'], $this->answer($case));
            $this->assertSame(count($case['exchanges']), $next);

            return;
        }

        $voice = $case['voice'] ?? false;
        $at = isset($case['at']) ? new DateTimeImmutable("@{$case['at']}") : null;
        $message = match (true) {
            isset($case['template']) => $voice ? Message::callTemplate($case['template'], $case['vars']) : Message::template($case['template'], $case['vars']),
            default => $voice ? Message::call($contract['text']) : Message::text($contract['text']),
        };
        $manager = $this->app->make(PayamakManager::class);
        if (isset($case['each'])) {
            $results = $manager->deliverEach($case['each'], $message, null, $case['allowDuplicates'] ?? null, $contract['id'], $at);
            $this->assertSame(count($case['result']['each']), count($results));
            foreach ($case['result']['each'] as $i => $expected) {
                $this->assertOutcome($expected, $results[$i]->receipt ?? $results[$i]->error);
            }
        } else {
            try {
                $outcome = $manager->deliver($contract['to'], $message, null, $case['allowDuplicates'] ?? null, $contract['id'], $at);
            } catch (SendFailed|SendUnconfirmed $e) {
                $outcome = $e;
            }
            $this->assertOutcome($case['result'], $outcome);
        }
        $this->assertSame(count($case['exchanges']), $next);
    }

    /** @param array<string, mixed> $expected */
    private function assertOutcome(array $expected, Receipt|SendFailed|SendUnconfirmed|null $outcome): void
    {
        $attempts = static fn (array $expected): array => array_map(static fn (array $attempt): Attempt => new Attempt($attempt['provider'], $attempt['reason'], Failure::from($attempt['failure'])), $expected);
        if ($outcome instanceof Receipt) {
            $this->assertSame($expected['sent'] ?? null, ['provider' => $outcome->provider, 'id' => $outcome->id]);
        } elseif ($outcome instanceof SendFailed) {
            $this->assertEquals($attempts($expected['failed'] ?? []), $outcome->attempts, $outcome->getMessage());
            $this->assertSame($expected['recipient'] ?? false, $outcome->recipient);
        } else {
            $this->assertEquals($attempts($expected['unconfirmed'] ?? []), $outcome?->attempts);
        }
    }

    /**
     * @param  array<string, mixed>  $case
     * @return array<string, mixed>
     */
    private function answer(array $case): array
    {
        $payamak = $this->app->make(PayamakManager::class);
        $provider = $case['providers'][0];
        try {
            switch ($case['ask']) {
                case 'status':
                    return ['status' => $payamak->status(new Receipt($provider, $case['id']))->value];
                case 'credit':
                    $balance = $payamak->credit($provider);

                    return ['balance' => ['amount' => $balance->amount, 'unit' => $balance->unit]];
                default:
                    return ['received' => array_map(static fn (ReceivedMessage $message): array => [
                        'id' => $message->id, 'from' => $message->from, 'to' => $message->to, 'text' => $message->text, 'at' => $message->at?->getTimestamp(),
                    ], $payamak->received($provider))];
            }
        } catch (RequestFailed $e) {
            $this->assertSame($provider, $e->provider);

            return ['error' => $e->reason, 'failure' => $e->failure->value];
        }
    }

    private static function sorted(mixed $value): mixed
    {
        if (is_array($value)) {
            if (! array_is_list($value)) {
                ksort($value);
            }
            $value = array_map(self::sorted(...), $value);
        }

        return $value;
    }

    /** What Guzzle throws for one of libcurl's codes. Only Guzzle 7 has the code in it. */
    private static function failure(Request $request, int $code): Throwable
    {
        $psr = $request->toPsrRequest();

        return match (true) {
            method_exists(ConnectException::class, 'getHandlerContext') => new ConnectException('', $psr, null, ['errno' => $code, 'pretransfer_time' => $code === 28 ? 0.1 : 0]),
            $code === 28 => new NetworkTimeoutException('', $psr),
            default => new ConnectException('', $psr),
        };
    }

    public function test_numbers(): void
    {
        $numbers = self::contract()['numbers'];
        foreach ($numbers['valid'] as $number => $expected) {
            $this->assertSame($expected, Number::normalize((string) $number));
        }
        foreach ($numbers['invalid'] as $number) {
            try {
                Number::normalize($number);
                $this->fail("$number isn't a mobile number.");
            } catch (InvalidMessage) {
            }
        }
    }

    /** Uses real sockets, because the answers above are not libcurl's own. */
    public function test_a_refused_connection_and_a_timeout_are_different(): void
    {
        $server = stream_socket_server('tcp://127.0.0.1:0');
        $this->assertNotFalse($server);
        $silent = 'http://'.stream_socket_get_name($server, false);
        $closed = stream_socket_server('tcp://127.0.0.1:0');
        $this->assertNotFalse($closed);
        $refused = 'http://'.stream_socket_get_name($closed, false);
        fclose($closed);

        $attempts = function (string $url): SendFailed|SendUnconfirmed {
            $this->settings(['provider' => 'smsir', 'timeout' => 0.3, 'accounts.smsir' => ['key' => 'a', 'sender' => '3000', 'url' => $url]]);
            try {
                $this->app->make(PayamakManager::class)->to('09121234567')->send('سلام');
            } catch (SendFailed|SendUnconfirmed $e) {
                return $e;
            }
            $this->fail('The message was sent.');
        };

        $this->assertEquals(new SendFailed([new Attempt('smsir', "couldn't connect to the provider", Failure::Unreachable)], false), $attempts($refused));
        $this->assertInstanceOf(SendFailed::class, $attempts('http://payamak.invalid'));
        $unconfirmed = $attempts($silent);
        $this->assertInstanceOf(SendUnconfirmed::class, $unconfirmed);
        $this->assertSame("the provider didn't answer in time", $unconfirmed->attempts[0]->reason);
        fclose($server);
    }

    /**
     * On a connection that it keeps, libcurl repeats a request by itself when the server closes it without an answer, and
     * the person would get the text twice. Uses a real server, because Http::fake() never connects.
     */
    public function test_a_request_without_an_answer_is_never_repeated(): void
    {
        if (! function_exists('pcntl_fork')) {
            $this->markTestSkipped('This test needs a second process.');
        }
        $server = stream_socket_server('tcp://127.0.0.1:0');
        $this->assertNotFalse($server);
        $url = 'http://'.stream_socket_get_name($server, false);
        $log = (string) tempnam(sys_get_temp_dir(), 'payamak');
        $child = pcntl_fork();
        if ($child === 0) {
            // Answers the first request and keeps its connection, and closes the others after it read them.
            try {
                $body = '{"meta":{"code":"OK"},"data":{"succeed":true,"requestId":"1"}}';
                while ($connection = stream_socket_accept($server, 5)) {
                    while (true) {
                        $length = 0;
                        $request = '';
                        while (($line = fgets($connection)) !== false && trim($line) !== '') {
                            $length = preg_match('/^content-length: (\d+)/i', $line, $match) ? (int) $match[1] : $length;
                            $request .= $line;
                        }
                        if ($request === '') {
                            break;
                        }
                        fread($connection, max($length, 1));
                        file_put_contents($log, 'x', FILE_APPEND);
                        clearstatcache();
                        if (filesize($log) > 1) {
                            break;
                        }
                        fwrite($connection, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: ".strlen($body)."\r\n\r\n$body");
                    }
                    fclose($connection);
                }
            } finally {
                posix_kill((int) getmypid(), SIGKILL);
            }
        }
        $this->settings(['provider' => 'mediana', 'timeout' => 2, 'accounts.mediana' => ['key' => 'a', 'sender' => '3000', 'url' => $url]]);
        $results = $this->app->make(PayamakManager::class)->to('09121234567', '09351234567')->sendEach('سلام');
        posix_kill($child, SIGKILL);
        pcntl_waitpid($child, $status);
        fclose($server);
        $requests = strlen((string) file_get_contents($log));
        unlink($log);
        $this->assertNotNull($results[0]->receipt);
        $this->assertInstanceOf(SendUnconfirmed::class, $results[1]->error);
        $this->assertSame(2, $requests);
    }
}
