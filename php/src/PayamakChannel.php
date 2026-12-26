<?php

namespace Negahi\Payamak;

use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Notifications\Notification;
use LogicException;
use Negahi\Payamak\Exceptions\SendUnconfirmed;

/** The "payamak" notification channel. */
final class PayamakChannel
{
    public function __construct(private readonly PayamakManager $manager) {}

    public function send(mixed $notifiable, Notification $notification): ?Receipt
    {
        $number = is_object($notifiable) && method_exists($notifiable, 'routeNotificationFor')
            ? $notifiable->routeNotificationFor('payamak', $notification)
            : null;
        if ($number === null || $number === '') {
            return null;
        }
        if (! method_exists($notification, 'toPayamak')) {
            throw new LogicException($notification::class.' has no toPayamak method.');
        }
        $message = $notification->toPayamak($notifiable);
        if (! $message instanceof Message) {
            $message = Message::text((string) $message);
        }

        try {
            return $this->manager->deliver((string) $number, $message, id: self::id($notification, (string) $number));
        } catch (SendUnconfirmed $e) {
            // The queue tries a job that throws again, and that could send the message twice.
            if ($notification instanceof ShouldQueue) {
                report($e);

                return null;
            }
            throw $e;
        }
    }

    /** The same number for each try of a queued notification, so a provider recognizes a message that it already got. */
    private static function id(Notification $notification, string $number): ?int
    {
        if (empty($notification->id)) {
            return null;
        }

        return max(1, (int) hexdec(substr(hash('sha256', $notification->id.$number), 0, 13)));
    }
}
