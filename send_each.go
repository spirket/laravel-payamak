package payamak

import (
	"context"
	"log/slog"
	"slices"
	"strconv"
)

// turn is one number of a text that goes to many.
type turn struct {
	id          int64
	to          string
	attempts    []Attempt
	unconfirmed bool
	recipient   bool
	receipt     *Receipt
	// canceled is the context's error, when it ended before the number's turn.
	canceled error
}

// deliverEach is the action behind [Pending.SendEach].
func (p *Pending) deliverEach(ctx context.Context, message Message) ([]SendResult, error) {
	if len(p.to) == 0 {
		return nil, &InvalidError{Reason: "the text has no numbers to go to"}
	}
	turns := make([]*turn, 0, len(p.to))
	seen := make(map[string]bool, len(p.to))
	for i, number := range p.to {
		to, err := normalize(number)
		if err != nil {
			return nil, &InvalidError{Reason: "number " + strconv.Itoa(i+1) + " of the list isn't an Iranian mobile number"}
		}
		if !seen[to] {
			seen[to] = true
			id := newID()
			if message.ID != 0 {
				id = message.ID + int64(len(turns))
			}
			turns = append(turns, &turn{id: id, to: to})
		}
	}
	op, err := begin(ctx)
	if err != nil {
		return nil, err
	}
	steps, err := op.steps(ctx, p, turns[0].to, message)
	if err != nil {
		return nil, err
	}

	var recorder *recorder
	if op.fake.Load() == nil {
		recorder = op.recorder()
	}
	allowDuplicates := op.allowsDuplicates(p)
	waiting := turns
	for i, step := range steps {
		waiting = op.sendAll(ctx, step, waiting, allowDuplicates, func(turn *turn, goesOn bool) {
			if recorder != nil && (!goesOn || i == len(steps)-1) {
				recorder.add(ctx, turn.record(message))
			}
		})
		if len(waiting) == 0 {
			break
		}
		if i < len(steps)-1 {
			last := waiting[0].attempts[len(waiting[0].attempts)-1]
			slog.WarnContext(ctx, "A provider didn't send a text to some numbers, so the next one gets them.",
				"provider", step.provider.name, "reason", last.Reason, "failure", last.Failure, "numbers", len(waiting), "next", steps[i+1].provider.name)
		}
	}

	results := make([]SendResult, len(turns))
	for i, turn := range turns {
		results[i] = turn.result()
	}
	if recorder != nil {
		// A number whose turn the context ended has no result to record.
		recorder.finish(ctx)
	}

	return results, nil
}

func (t *turn) record(message Message) record {
	message.ID = t.id
	result := t.result()

	return record{t.to, message, result.Receipt, t.attempts, result.Err}
}

func (t *turn) result() SendResult {
	switch {
	case t.receipt != nil:
		return SendResult{To: t.to, Receipt: *t.receipt}
	case t.canceled != nil:
		return SendResult{To: t.to, Err: t.canceled}
	default:
		return SendResult{To: t.to, Err: failure(t.attempts, t.unconfirmed, t.recipient)}
	}
}

// sendAll sends the text through one provider and returns the numbers for the
// next one. It calls done for each number that was tried or given up. When the
// provider itself seems to be the problem, the rest of the numbers move on without
// a request.
func (s operation) sendAll(ctx context.Context, step step, turns []*turn, allowDuplicates bool, done func(turn *turn, goesOn bool)) []*turn {
	var waiting []*turn
	var streak streak
	for group := range slices.Chunk(turns, max(step.provider.atOnce, 1)) {
		if err := ctx.Err(); err != nil {
			for _, turn := range group {
				if turn.unconfirmed {
					done(turn, false)
				} else {
					turn.canceled = err
				}
			}
			continue
		}
		var results []result
		if untried := streak.untried(); untried != nil {
			results = slices.Repeat([]result{*untried}, len(group))
		} else {
			results = s.trySome(ctx, step, group)
			streak.add(results)
		}
		for i, turn := range group {
			result := results[i]
			if result.outcome == accepted {
				turn.receipt = &Receipt{Provider: step.provider.name, ID: result.id}
				done(turn, false)
				continue
			}
			turn.attempts = append(turn.attempts, Attempt{Provider: step.provider.name, Reason: result.reason, Failure: result.failure})
			turn.unconfirmed = turn.unconfirmed || result.outcome == unknown
			turn.recipient = result.outcome == refused
			goesOn := result.outcome == rejected || result.outcome == unknown && allowDuplicates
			if goesOn {
				waiting = append(waiting, turn)
			}
			done(turn, goesOn)
		}
	}

	return waiting
}

// streak counts the requests in a row that failed in the same way for all their
// numbers.
type streak struct {
	last  result
	count int
}

func (s *streak) add(results []result) {
	first := results[0]
	if slices.ContainsFunc(results, func(r result) bool {
		return r.outcome != rejected && r.outcome != unknown || patience(r.failure) != patience(first.failure)
	}) {
		*s = streak{}

		return
	}
	if patience(s.last.failure) != patience(first.failure) {
		s.count = 0
	}
	s.last = first
	s.count++
}

// untried is the result of the numbers that the provider doesn't get anymore. It
// is nil while the provider is worth another request.
func (s *streak) untried() *result {
	if s.count == 0 || s.count < patience(s.last.failure) {
		return nil
	}
	if patience(s.last.failure) == 1 {
		// The reason is the account's, so it is true for every number.
		return &s.last
	}
	untried := reject("not tried, because the provider failed for the numbers before this one: "+s.last.reason, s.last.failure)
	if untried.failure == FailureNoAnswer {
		// This number certainly wasn't sent.
		untried.failure = FailureUnreachable
	}

	return &untried
}

// patience is how many requests in a row can fail in this way before the provider
// is the problem, and not the numbers.
func patience(failure Failure) int {
	switch failure {
	case FailureNoCredit, FailureInvalidKey:
		return 1
	case FailureNoAnswer, FailureUnreachable:
		return 3
	case FailureRateLimited:
		return 5
	default:
		// Some providers have one code for a number that they don't send to and for a
		// line that is off.
		return 20
	}
}

// trySome sends the text to some numbers, in one request when the provider can.
func (s operation) trySome(ctx context.Context, step step, turns []*turn) []result {
	deliveries := make([]Delivery, len(turns))
	for i, turn := range turns {
		deliveries[i] = step.delivery
		deliveries[i].ID, deliveries[i].To = turn.id, turn.to
	}
	p := step.provider
	one := func(d Delivery) result { step.delivery = d; return s.try(ctx, step) }
	if len(deliveries) == 1 {
		return []result{one(deliveries[0])}
	}

	api := p.api(&s.cfg, false)
	if p.needsSender && api.Sender == "" {
		return forAll(deliveries, missingSender(p))
	}
	results := p.many(ctx, api, deliveries)
	if !slices.ContainsFunc(results, func(r result) bool { return r.outcome != refused }) {
		// One wrong number can make a provider refuse the whole request.
		for i, d := range deliveries {
			results[i] = one(d)
		}

		return results
	}
	for i, d := range deliveries {
		if results[i].outcome != unknown || p.confirm == nil {
			continue
		}
		confirmed := p.confirm(ctx, api, d)
		if confirmed.outcome == unknown {
			break
		}
		results[i] = confirmed
	}

	return results
}
