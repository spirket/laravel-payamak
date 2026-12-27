package payamak

import "strings"

// Failure is why a provider failed, for your own text or alert. The provider's
// words are in the reason beside it.
type Failure string

const (
	// FailureUnreachable means that the provider couldn't be reached, or that it
	// said that it is down or busy.
	FailureUnreachable Failure = "unreachable"
	// FailureRateLimited means too many requests or messages for now, such as a
	// limit for each minute or each day.
	FailureRateLimited Failure = "rate_limited"
	// FailureNoCredit means that the account doesn't have enough credit.
	FailureNoCredit Failure = "no_credit"
	// FailureInvalidKey means that the key, the username, or the password is wrong.
	FailureInvalidKey Failure = "invalid_key"
	// FailureTemplateMissing means that the provider doesn't have the template, or
	// hasn't approved it.
	FailureTemplateMissing Failure = "template_missing"
	// FailureRefused means that the number is the problem: it is wrong, or its
	// owner blocked messages like this one.
	FailureRefused Failure = "refused"
	// FailureNoAnswer means that the answer never came or can't be read, so the
	// message may have been sent.
	FailureNoAnswer Failure = "no_answer"
	// FailureRejected means that the provider didn't send the message for another
	// reason, such as a wrong sender line.
	FailureRejected Failure = "rejected"
)

// Attempt is one provider's part in a message that failed.
type Attempt struct {
	// Provider is the provider's name.
	Provider string
	// Reason is what the provider answered, or why it couldn't be reached.
	Reason string
	// Failure is the kind of the reason.
	Failure Failure
}

// InvalidError reports a message that can't be sent as it is, such as one to a
// wrong number. No provider was asked.
type InvalidError struct {
	// Reason says what is wrong.
	Reason string
}

// invalid makes an [*InvalidError] of a mistake in the settings.
func invalid(err error) error {
	return &InvalidError{Reason: strings.TrimPrefix(err.Error(), "payamak: ")}
}

// Error implements error.
func (e *InvalidError) Error() string { return "payamak: " + e.Reason }

// Permanent stops the queue from trying again.
func (e *InvalidError) Permanent() bool { return true }

// FailedError reports that no provider sent the message. It is safe to try
// again.
type FailedError struct {
	// Attempts has every provider that was tried, in order.
	Attempts []Attempt
	// Recipient reports that the number is the problem: it doesn't exist, or
	// its owner blocked messages like this one. Other providers aren't tried.
	Recipient bool
}

// Error implements error.
func (e *FailedError) Error() string {
	return "payamak: the message wasn't sent: " + describe(e.Attempts)
}

// Permanent stops the queue from trying again when the number is the problem.
func (e *FailedError) Permanent() bool { return e.Recipient }

// UnconfirmedError reports that a provider may have sent the message, such as
// when its answer never came. Sending again could deliver it twice.
type UnconfirmedError struct {
	// Attempts has every provider that was tried, in order. The message may
	// have been sent by any whose answer is missing.
	Attempts []Attempt
}

// Error implements error.
func (e *UnconfirmedError) Error() string {
	return "payamak: the message may have been sent, but no provider confirmed it: " + describe(e.Attempts)
}

// Permanent stops the queue from trying again.
func (e *UnconfirmedError) Permanent() bool { return true }

// RequestError reports that a provider didn't answer [Status], [Credit], or
// [Received]. Nothing was sent, and it is safe to ask again.
type RequestError struct {
	// Provider is the provider's name.
	Provider string
	// Reason is what the provider answered, or why it couldn't be reached.
	Reason string
	// Failure is the kind of the reason.
	Failure Failure
}

// Error implements error.
func (e *RequestError) Error() string { return "payamak: " + e.Provider + ": " + e.Reason }

func describe(attempts []Attempt) string {
	parts := make([]string, len(attempts))
	for i, attempt := range attempts {
		parts[i] = attempt.Provider + ": " + attempt.Reason
	}

	return strings.Join(parts, "; ")
}
