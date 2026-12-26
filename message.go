package payamak

import (
	"fmt"
	"maps"
	"math/rand/v2"
	"slices"
	"strings"
)

// Vars has the values of a template's variables.
type Vars map[string]string

// normalize writes an Iranian mobile number as 09121234567.
func normalize(number string) (string, error) {
	digits := strings.Map(func(r rune) rune {
		switch {
		case r >= '۰' && r <= '۹':
			return r - '۰' + '0'
		case r >= '٠' && r <= '٩':
			return r - '٠' + '0'
		case strings.ContainsRune(" -.()\u00a0\u200c\u200e\u200f\u202a\u202b\u202c\u2066\u2067\u2069", r):
			return -1
		}

		return r
	}, number)
	for _, prefix := range []string{"+98", "0098", "98", "0"} {
		if rest, ok := strings.CutPrefix(digits, prefix); ok && len(rest) == 10 {
			digits = rest
			break
		}
	}
	if len(digits) != 10 || digits[0] != '9' || !isNumber(digits) {
		return "", &InvalidError{Reason: fmt.Sprintf("%q isn't an Iranian mobile number, such as 09121234567", number)}
	}

	return "0" + digits, nil
}

// newID returns a number that every provider, and JavaScript, can hold.
func newID() int64 {
	return rand.Int64N(1<<53-1) + 1
}

// fill makes the provider's version of a template.
func (t Template) fill(d Delivery, name string, p provider, vars Vars) (Delivery, error) {
	invalid := func(format string, args ...any) (Delivery, error) {
		return Delivery{}, &InvalidError{Reason: fmt.Sprintf("the template %q ", name) + fmt.Sprintf(format, args...)}
	}
	if t.Text != "" {
		text, missing := expand(t.Text, vars)
		if missing != "" {
			return invalid("needs the variable %q", missing)
		}
		d.Text = text

		return d, nil
	}

	d.Template = t.ID
	params := t.Params
	if len(params) == 0 {
		params = slices.Sorted(maps.Keys(vars))
		if p.positional && len(params) > 1 {
			return invalid("has %d variables, so list them in order in Params for %s", len(params), p.name)
		}
	}
	for _, item := range params {
		label, variable, ok := strings.Cut(item, "=")
		if !ok {
			variable = label
		}
		value, found := vars[variable]
		if !found {
			return invalid("needs the variable %q", variable)
		}
		d.Params = append(d.Params, Param{Name: label, Value: value})
	}

	return d, nil
}

// expand puts the variables in text, once, so a value with braces stays as it
// is. It returns the name of a variable that vars lacks.
func expand(text string, vars Vars) (expanded, missing string) {
	var out strings.Builder
	for {
		before, rest, ok := strings.Cut(text, "{")
		name, after, closed := strings.Cut(rest, "}")
		if !ok || !closed {
			return out.String() + text, ""
		}
		value, found := vars[name]
		if !found {
			return "", name
		}
		out.WriteString(before + value)
		text = after
	}
}
