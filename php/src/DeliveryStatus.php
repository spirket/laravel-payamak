<?php

namespace Negahi\Payamak;

/** What became of a message after a provider accepted it. The providers have more kinds than these. */
enum DeliveryStatus: string
{
    /** The provider still has the message, or it waits for its time. */
    case Pending = 'pending';
    /** The operator has the message. */
    case Sent = 'sent';
    /** The phone got the message. */
    case Delivered = 'delivered';
    /** The operator had the message and the phone didn't get it. */
    case Undelivered = 'undelivered';
    /** The number's owner blocked messages like this one. */
    case Blocked = 'blocked';
    /** The message never went out, or was canceled. */
    case Failed = 'failed';
    /** The provider doesn't know, such as for an old message. */
    case Unknown = 'unknown';
}
