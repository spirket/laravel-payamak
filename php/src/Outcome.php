<?php

namespace Negahi\Payamak;

/** What became of a message at one provider. */
enum Outcome
{
    case Sent;
    /** The message wasn't sent, and another provider can send it. */
    case Rejected;
    /** The number is the problem, for every provider. */
    case Refused;
    /** The message may have been sent. */
    case Unknown;
}
