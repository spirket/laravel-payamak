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

	allowDuplicates := op.allowsDuplicates(p)
	waiting := turns
	for i, step := range steps {
		if waiting = op.sendAll(ctx, step, waiting, allowDuplicates); len(waiting) == 0 {
			break
		}
		if i < len(steps)-1 {
			last := waiting[0].attempts[len(waiting[0].attempts)-1]
			slog.WarnContext(ctx, "A provider didn't send a text to some numbers, so the next one gets them.",
				"provider", step.provider.name, "reason", last.Reason, "failure", last.Failure, "numbers", len(waiting), "next", steps[i+1].provider.name)
		}
	}

	results := make([]SendResult, len(turns))
	records := make([]record, 0, len(turns))
	for i, turn := range turns {
		results[i] = turn.result()
		if turn.canceled == nil {
			own := message
			own.ID = turn.id
			records = append(records, record{turn.to, own, results[i].Receipt, turn.attempts, results[i].Err})
		}
	}
	if op.fake.Load() == nil {
		op.record(ctx, records...)
	}

	return results, nil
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
// next one. When the provider rejects a whole request, the reason isn't in a
// number, so the rest of the numbers move on without another request.
func (s operation) sendAll(ctx context.Context, step step, turns []*turn, allowDuplicates bool) []*turn {
	var waiting []*turn
	var rejection *result
	for group := range slices.Chunk(turns, max(step.provider.atOnce, 1)) {
		if err := ctx.Err(); err != nil {
			for _, turn := range group {
				if !turn.unconfirmed {
					turn.canceled = err
				}
			}
			continue
		}
		var results []result
		if rejection != nil {
			results = slices.Repeat([]result{*rejection}, len(group))
		} else {
			results = s.trySome(ctx, step, group)
			if !slices.ContainsFunc(results, func(r result) bool { return r.outcome != rejected }) {
				rejection = &results[0]
			}
		}
		for i, turn := range group {
			result := results[i]
			if result.outcome == accepted {
				turn.receipt = &Receipt{Provider: step.provider.name, ID: result.id}
				continue
			}
			turn.attempts = append(turn.attempts, Attempt{Provider: step.provider.name, Reason: result.reason, Failure: result.failure})
			turn.unconfirmed = turn.unconfirmed || result.outcome == unknown
			turn.recipient = result.outcome == refused
			if result.outcome == rejected || result.outcome == unknown && allowDuplicates {
				waiting = append(waiting, turn)
			}
		}
	}

	return waiting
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
