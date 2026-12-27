<?php

namespace Negahi\Payamak;

/** Why a provider failed, for your own text or alert. The provider's words are in the attempt's reason. */
enum Failure: string
{
    /** The provider couldn't be reached, or it said that it is down or busy. */
    case Unreachable = 'unreachable';
    /** Too many requests or messages for now, such as a limit for each minute or each day. */
    case RateLimited = 'rate_limited';
    /** The account doesn't have enough credit. */
    case NoCredit = 'no_credit';
    /** The key, the username, or the password is wrong. */
    case InvalidKey = 'invalid_key';
    /** The provider doesn't have the template, or hasn't approved it. */
    case TemplateMissing = 'template_missing';
    /** The number is the problem: it is wrong, or its owner blocked messages like this one. */
    case Refused = 'refused';
    /** The answer never came or can't be read, so the message may have been sent. */
    case NoAnswer = 'no_answer';
    /** The provider didn't send the message for another reason, such as a wrong sender line. */
    case Rejected = 'rejected';
}
