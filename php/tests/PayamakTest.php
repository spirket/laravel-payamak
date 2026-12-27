<?php

namespace Negahi\Payamak\Tests;

use Illuminate\Bus\Queueable;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Notifications\Notifiable;
use Illuminate\Notifications\Notification;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Notification as Notifications;
use Illuminate\Support\Facades\Schema;
use Negahi\Payamak\Balance;
use Negahi\Payamak\Contracts\Caller;
use Negahi\Payamak\Contracts\Provider;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\DeliveryStatus;
use Negahi\Payamak\Events\CreditLow;
use Negahi\Payamak\Events\MessageFailed;
use Negahi\Payamak\Events\MessageSent;
use Negahi\Payamak\Exceptions\InvalidMessage;
use Negahi\Payamak\Exceptions\InvalidSettings;
use Negahi\Payamak\Exceptions\PayamakException;
use Negahi\Payamak\Exceptions\RequestFailed;
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;
use Negahi\Payamak\Facades\Payamak;
use Negahi\Payamak\Message;
use Negahi\Payamak\Receipt;
use Negahi\Payamak\ReceivedMessage;
use Negahi\Payamak\Result;
use Negahi\Payamak\Testing\SentMessage;
use RuntimeException;

final class PayamakTest extends TestCase
{
    use RefreshDatabase;

    private function withFailover(): void
    {
        $this->settings(['provider' => 'kavenegar', 'failover' => 'smsir', 'accounts.kavenegar.key' => 'a', 'accounts.smsir.key' => 'b']);
    }

    /** @param class-string<PayamakException> $class */
    private function assertFails(string $class, callable $send, string $message = ''): PayamakException
    {
        try {
            $send();
        } catch (PayamakException $e) {
            $this->assertInstanceOf($class, $e, $e->getMessage());
            $this->assertStringContainsString($message, $e->getMessage());

            return $e;
        }
        $this->fail("$class wasn't thrown.");
    }

    public function test_the_fake_provider_fills_the_inbox(): void
    {
        $this->get('/payamak')->assertOk()->assertSee('No messages yet');

        $receipt = Payamak::to('۰۹۱۲ ۱۲۳ ۴۵۶۷')->send('سلام <b>علی</b>');
        $this->assertSame('fake', $receipt->provider);
        $this->assertNotSame('', $receipt->id);
        Payamak::to('09351234567')->template('login', ['code' => 4821]);

        $response = $this->get('/payamak')->assertOk()->assertSee('09121234567')->assertSee('سلام <b>علی</b>')->assertSee('login')->assertSee('4821');
        $this->assertStringContainsString('no-store', (string) $response->headers->get('Cache-Control'));
    }

    public function test_the_fake_provider_can_fail(): void
    {
        $this->settings(['fake_result' => 'failed']);
        $this->assertFails(SendFailed::class, fn () => Payamak::to('09121234567')->send('سلام'));
        $this->settings(['fake_result' => 'unconfirmed']);
        $this->assertFails(SendUnconfirmed::class, fn () => Payamak::to('09121234567')->send('سلام'));

        $this->assertSame(['failed', 'unconfirmed'], DB::table('payamak_messages')->orderBy('id')->pluck('status')->all());
    }

    public function test_storing_is_off_for_other_providers_until_it_is_turned_on(): void
    {
        Payamak::extend('mypanel', fn () => new class implements Provider
        {
            public function send(Delivery $delivery): Result
            {
                return $delivery->text === 'throw' ? throw new RuntimeException('broken') : Result::sent("g-$delivery->to");
            }
        });
        $this->settings(['provider' => 'mypanel']);
        $this->assertSame('g-09121234567', Payamak::to('09121234567')->send('hi')->id);
        $this->assertSame(0, DB::table('payamak_messages')->count());

        $this->settings(['store' => true]);
        Payamak::to('09121234567')->send('hi');
        $this->assertFails(SendUnconfirmed::class, fn () => Payamak::to('09121234567')->send('throw'), 'broken');
        $this->assertSame(['sent', 'unconfirmed'], DB::table('payamak_messages')->orderBy('id')->pluck('status')->all());

        $this->assertFails(InvalidSettings::class, fn () => Payamak::extend('kavenegar', fn () => throw new RuntimeException));
    }

    public function test_a_missing_table_or_a_wrong_listener_does_not_fail_a_message(): void
    {
        Schema::drop('payamak_messages');
        Event::listen(MessageSent::class, fn () => throw new RuntimeException('a mistake'));

        $this->assertSame('fake', DB::transaction(fn () => Payamak::to('09121234567')->send('سلام'))->provider);
    }

    public function test_events(): void
    {
        Event::fake([MessageSent::class, MessageFailed::class]);
        Payamak::to('09121234567')->send('سلام');
        $this->settings(['fake_result' => 'failed']);
        $this->assertFails(SendFailed::class, fn () => Payamak::to('09121234567')->send('سلام'));

        Event::assertDispatched(fn (MessageSent $event) => $event->to === '09121234567' && $event->message->text === 'سلام' && $event->receipt->provider === 'fake');
        Event::assertDispatched(fn (MessageFailed $event) => $event->exception instanceof SendFailed);
    }

    public function test_the_test_fake_goes_through_failover(): void
    {
        $this->withFailover();
        Http::preventStrayRequests();
        $sms = Payamak::fake();
        $sms->assertNothingSent();
        $send = fn () => Payamak::to('09121234567')->send('سلام');

        $this->assertSame('kavenegar', $send()->provider);
        $sms->fail('kavenegar');
        $this->assertSame('smsir', $send()->provider);

        $sms->work()->loseAnswer('kavenegar');
        $this->assertFails(SendUnconfirmed::class, $send);
        $this->assertSame('smsir', Payamak::to('09121234567')->allowDuplicates()->send('سلام')->provider);
        $sms->work()->refuse();
        $refused = $this->assertFails(SendFailed::class, $send);
        $this->assertTrue($refused instanceof SendFailed && $refused->recipient && count($refused->attempts) === 1);
        $sms->work()->fail();
        $failed = $this->assertFails(SendFailed::class, $send);
        $this->assertTrue($failed instanceof SendFailed && ! $failed->recipient && count($failed->attempts) === 2);

        $sms->assertSentCount(3)->assertSent(fn (SentMessage $sent) => $sent->to === '09121234567' && $sent->provider === 'smsir');
    }

    public function test_a_message_can_choose_its_providers(): void
    {
        $this->withFailover();
        $sms = Payamak::fake()->fail('kavenegar');

        $this->assertFails(SendFailed::class, fn () => Payamak::to('09121234567')->failover()->send('a'));
        $this->assertSame('smsir', Payamak::to('09121234567')->via('smsir')->send('b')->provider);
        $this->assertFails(InvalidSettings::class, fn () => Payamak::to('09121234567')->via('niksms')->send('c'), 'NIKSMS_PASSWORD');
        $sms->assertSentCount(1);
    }

    public function test_notifications(): void
    {
        $this->withFailover();
        $sms = Payamak::fake();
        $user = new User('09121234567');

        $user->notify(new OrderSent(Message::text('ارسال شد')->via('smsir')));
        $user->notify(new OrderSent('در راه'));
        (new User(null))->notify(new OrderSent('هیچ'));
        Notifications::route('payamak', '09351234567')->notify(new OrderSent(Message::template('12', ['code' => '1'])));

        $this->assertSame(['smsir', 'kavenegar', 'kavenegar'], array_map(fn (SentMessage $sent) => $sent->provider, $sms->sent()));
        $sms->assertSent(fn (SentMessage $sent) => $sent->to === '09351234567' && $sent->message->template === '12');
    }

    public function test_the_queue_does_not_send_an_unconfirmed_notification_again(): void
    {
        $this->withFailover();
        Payamak::fake()->loseAnswer();
        $user = new User('09121234567');

        $this->assertFails(SendUnconfirmed::class, fn () => $user->notify(new OrderSent('سلام')));
        $user->notify(new QueuedOrderSent('سلام'));
        Payamak::fake()->fail();
        $this->assertFails(SendFailed::class, fn () => $user->notify(new QueuedOrderSent('سلام')));
    }

    public function test_a_queued_notification_keeps_its_id(): void
    {
        $this->settings(['provider' => 'kavenegar', 'accounts.kavenegar.key' => 'a']);
        Http::fake(['*' => Http::response(['return' => ['status' => 418, 'message' => '']], 418)]);
        $notification = new OrderSent('سلام');
        $notification->id = 'd5f0c1f2-1111-4222-8333-444455556666';
        foreach ([1, 2] as $_) {
            $this->assertFails(SendFailed::class, fn () => (new User('09121234567'))->notifyNow($notification));
        }

        $ids = Http::recorded()->map(fn (array $pair) => $pair[0]['localid'])->unique();
        $this->assertCount(1, $ids);
    }

    public function test_wrong_messages_never_reach_a_provider(): void
    {
        $this->withFailover();
        $this->settings(['templates' => [
            'order' => ['kavenegar' => ['id' => 'order'], 'smsir' => ['id' => 12, 'params' => ['NAME=name']]],
            'nik' => ['niksms' => ['text' => '{code}']],
            'text' => ['kavenegar' => ['text' => '{name} {code}']],
        ]]);
        $sms = Payamak::fake();
        $template = fn (string $name, array $vars) => fn () => Payamak::to('09121234567')->template($name, $vars);

        $this->assertFails(InvalidMessage::class, fn () => Payamak::to('02188776655')->send('سلام'), "isn't an Iranian mobile number");
        $this->assertFails(InvalidMessage::class, fn () => Payamak::to('09121234567')->send('  '), 'has no text');
        $this->assertFails(InvalidMessage::class, $template('order', ['name' => 'a', 'number' => 'b']), 'list them in order');
        $this->assertFails(InvalidMessage::class, $template('order', ['number' => 'b']), 'needs the variable "name"');
        $this->assertFails(InvalidMessage::class, $template('nik', ['code' => '1']), 'has no version for');
        $this->assertFails(InvalidMessage::class, $template('text', ['name' => 'a']), 'needs the variable "code"');
        $sms->assertNothingSent();

        $template('text', ['name' => '{code}', 'code' => '1'])();
        $sms->assertSentCount(1);
    }

    public function test_wrong_settings(): void
    {
        $wrong = [
            'no text message provider "kavengar"' => ['provider' => 'kavengar'],
            'needs KAVENEGAR_API_KEY' => ['provider' => 'kavenegar'],
            'needs MELIPAYAMAK_USERNAME' => ['provider' => 'melipayamak', 'accounts.melipayamak.key' => 'a'],
            'SMSIR_SENDER' => ['provider' => 'smsir', 'accounts.smsir' => ['key' => 'a', 'sender' => '+98']],
            'needs FARAZSMS_API_KEY' => ['failover' => 'farazsms'],
            "Failover can't use fake" => ['failover' => 'fake'],
            'PAYAMAK_TIMEOUT must be' => ['timeout' => 0],
            'PAYAMAK_FAKE_RESULT is "no"' => ['fake_result' => 'no'],
            'SMSIR_LOW_CREDIT must be' => ['accounts.smsir' => ['key' => 'a', 'low_credit' => '1.5']],
            'needs SMSIR_API_KEY' => ['accounts.smsir.low_credit' => '5'],
            "can't ask amoot for credit" => ['accounts.amoot.low_credit' => '5'],
            'PAYAMAK_LOW_CREDIT_NUMBERS' => ['low_credit_numbers' => '123'],
            "isn't a provider" => ['templates' => ['login' => ['kavengar' => ['id' => 'a']]]],
            'must be a number' => ['templates' => ['login' => ['smsir' => ['id' => 'login']]]],
            'has no templates' => ['templates' => ['login' => ['niksms' => ['id' => 'login']]]],
            'sends only templates' => ['templates' => ['login' => ['msgway' => ['text' => '{code}']]]],
            'either an id or a text' => ['templates' => ['login' => ['kavenegar' => []]]],
        ];
        $config = config('payamak');
        foreach ($wrong as $message => $settings) {
            config(['payamak' => $config]);
            $this->settings($settings);
            $this->assertFails(InvalidSettings::class, fn () => Payamak::to('09121234567')->send('سلام'), $message);
        }
    }

    public function test_calls(): void
    {
        Payamak::to('09121234567')->call('کد شما ۴۸۲۱');
        $this->get('/payamak')->assertOk()->assertSee('voice call');

        $this->withFailover();
        $this->settings(['accounts.farazsms.key' => 'c']);
        Payamak::extend('texts', fn () => new class implements Provider
        {
            public function send(Delivery $delivery): Result
            {
                return Result::sent('text');
            }
        })->extend('calls', fn () => new class implements Caller
        {
            public function send(Delivery $delivery): Result
            {
                return Result::sent('text');
            }

            public function call(Delivery $delivery): Result
            {
                return Result::sent("call-$delivery->text");
            }
        });
        $receipt = Payamak::to('09121234567')->via('texts')->failover('calls')->call('hi');
        $this->assertSame(['calls', 'call-hi'], [$receipt->provider, $receipt->id]);

        $sms = Payamak::fake();
        $this->assertFails(
            InvalidMessage::class,
            fn () => Payamak::to('09121234567')->via('smsir')->failover('farazsms', 'texts')->call('سلام'),
            'smsir has no voice calls; farazsms reads only a code in a call, so the text must have only digits; texts has no voice calls',
        );
        Payamak::to('09121234567')->callTemplate('login', ['code' => 1234]);
        $sms->assertSentCount(1)->assertSent(fn (SentMessage $sent) => $sent->provider === 'kavenegar' && $sent->message->voice);
    }

    public function test_the_application_can_find_templates(): void
    {
        $this->withFailover();
        $this->settings(['templates' => [
            'login' => ['kavenegar' => ['text' => 'settings {code}']],
            'order' => ['kavenegar' => ['text' => 'settings {code}']],
        ]]);
        Payamak::findTemplatesUsing(fn (string $name): ?array => match ($name) {
            'login' => ['smsir' => ['text' => 'table {code}']],
            'wrong' => ['smsir' => ['id' => 'letters']],
            'broken' => throw new RuntimeException('the database is down'),
            default => null,
        });
        $sms = Payamak::fake();
        $send = fn (string $name) => Payamak::to('09121234567')->template($name, ['code' => 1]);

        $this->assertSame('smsir', $send('login')->provider);
        $this->assertSame('kavenegar', $send('order')->provider);
        $this->assertSame('kavenegar', $send('its-own-name')->provider);
        $this->assertFails(InvalidSettings::class, fn () => $send('wrong'), 'must be a number');
        $sms->assertSentCount(3);

        $this->expectExceptionMessage('the database is down');
        $send('broken');
    }

    public function test_a_text_can_wait(): void
    {
        $this->settings(['accounts.mediana.key' => 'a', 'accounts.smsir.key' => 'b', 'accounts.magfa' => ['username' => 'c', 'key' => 'd']]);
        $sms = Payamak::fake();
        $at = now()->addHour();

        Payamak::to('09121234567')->via('mediana')->failover('smsir')->at($at)->send('سلام');
        $sms->assertSent(static fn (SentMessage $sent): bool => $sent->provider === 'smsir' && $sent->at?->getTimestamp() === $at->getTimestamp());

        $pending = static fn (string $provider) => Payamak::to('09121234567')->via($provider)->failover();
        $this->assertFails(InvalidMessage::class, static fn () => $pending('magfa')->at($at)->send('سلام'), "magfa can't send at a later time");
        $this->assertFails(InvalidMessage::class, static fn () => $pending('smsir')->at($at)->template('123'), "smsir can't send a template at a later time");
        $this->assertFails(InvalidMessage::class, static fn () => $pending('smsir')->at(now()->subMinute())->send('سلام'), 'in the past');
        $this->assertFails(InvalidMessage::class, static fn () => $pending('smsir')->at($at)->call('1234'), "A call can't wait");
        $sms->assertSentCount(1);
    }

    public function test_questions(): void
    {
        $this->withFailover();
        $this->settings(['accounts.amoot.key' => 'c']);
        $receipt = new Receipt('kavenegar', '1');

        // The fake provider answers without Payamak::fake().
        $this->assertSame(DeliveryStatus::Delivered, Payamak::status(new Receipt('fake', '1')));
        $this->assertSame([], Payamak::received('fake'));
        $this->assertFails(InvalidSettings::class, static fn () => Payamak::status(new Receipt('amoot', '1')), "can't ask amoot for delivery reports");
        $this->assertFails(InvalidSettings::class, static fn () => Payamak::credit('nobody'));

        $sms = Payamak::fake()
            ->reportAs(DeliveryStatus::Blocked)
            ->setCredit(new Balance(5000, 'rial'))
            ->receive(new ReceivedMessage('09351234567', 'لغو'));
        $this->assertSame(DeliveryStatus::Blocked, Payamak::status($receipt));
        $this->assertSame(5000.0, Payamak::credit('kavenegar')->amount);
        $this->assertCount(1, Payamak::received('kavenegar'));
        $this->assertCount(0, Payamak::received('kavenegar'));
        $sms->fail('kavenegar');
        $this->assertFails(RequestFailed::class, static fn () => Payamak::status($receipt), 'kavenegar: ');
    }

    public function test_a_text_goes_to_many_numbers(): void
    {
        $this->withFailover();
        $sms = Payamak::fake();

        $results = Payamak::to('۰۹۱۲۱۲۳۴۵۶۷', '0935 123 4567', '+989121234567')->sendEach('سلام');
        $this->assertSame(['09121234567', '09351234567'], array_column($results, 'to'));
        $this->assertSame('kavenegar', $results[1]->receipt?->provider);
        $sms->assertSentCount(2);

        $sms->fail('kavenegar');
        $results = Payamak::to('09121234567', '09351234567')->sendEach('سلام');
        $this->assertSame('smsir', $results[0]->receipt?->provider);
        $results = Payamak::to('09121234567', '09351234567')->failover()->sendEach('سلام');
        $this->assertNull($results[1]->receipt);
        $this->assertInstanceOf(SendFailed::class, $results[1]->error);

        $this->assertFails(InvalidMessage::class, static fn () => Payamak::to('09121234567', '123')->sendEach('سلام'), "Number 2 of the list isn't an Iranian mobile number");
        $this->assertFails(InvalidMessage::class, static fn () => Payamak::to()->sendEach('سلام'), 'The text has no numbers to go to');
        $this->assertFails(InvalidMessage::class, static fn () => Payamak::to('09121234567', '09351234567')->send('سلام'), 'only sendEach');
        $sms->assertSentCount(4);
    }

    public function test_low_credit_alerts_once(): void
    {
        $this->settings([
            'provider' => 'smsir', 'failover' => 'amoot', 'low_credit_numbers' => '09121234567,09351234567',
            'accounts.smsir' => ['key' => 'a', 'low_credit' => '500'], 'accounts.amoot.key' => 'b', 'accounts.kavenegar.key' => 'c',
        ]);
        $low = [];
        Event::listen(function (CreditLow $event) use (&$low): void {
            $low[] = $event;
        });
        $sms = Payamak::fake()->setCredit(new Balance(501, 'toman'));

        $credits = Payamak::credits();
        $this->assertSame(['smsir', 'amoot', 'kavenegar'], array_column($credits, 'provider'));
        $this->assertSame(500, $credits[0]->limit);
        $this->assertFalse($credits[0]->isLow());

        foreach ([[501, 0], [500, 1], [300, 1], [900, 1], [100.5, 2]] as [$credit, $alerts]) {
            $sms->setCredit(new Balance($credit, 'toman'));
            $this->artisan('payamak:credit', ['--alert' => true])->assertSuccessful()->run();
            $this->assertCount($alerts, $low, "at $credit");
            $sms->assertSentCount($alerts * 2);
        }
        $sms->assertSent(static fn (SentMessage $sent): bool => $sent->to === '09351234567'
            && $sent->message->text === 'اعتبار پنل پیامک smsir کم شده است: 100.5 تومان');
        $this->artisan('payamak:credit')->expectsOutputToContain('Low')->assertSuccessful()->run();
        $this->artisan('schedule:list')->expectsOutputToContain('payamak:credit --alert')->run();

        $sms->fail('smsir');
        $this->artisan('payamak:credit', ['--alert' => true])->assertSuccessful()->run();
        $this->assertCount(2, $low);
    }
}

final class User
{
    use Notifiable;

    public function __construct(public ?string $mobile) {}

    public function routeNotificationForPayamak(): ?string
    {
        return $this->mobile;
    }

    public function getKey(): int
    {
        return 1;
    }
}

class OrderSent extends Notification
{
    public function __construct(public Message|string $message) {}

    /** @return list<string> */
    public function via(): array
    {
        return ['payamak'];
    }

    public function toPayamak(): Message|string
    {
        return $this->message;
    }
}

final class QueuedOrderSent extends OrderSent implements ShouldQueue
{
    use Queueable;
}
