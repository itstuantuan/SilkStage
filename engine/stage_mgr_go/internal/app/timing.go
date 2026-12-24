package app

import (
	"fmt"
	"os"
	"time"
)

// A short acceleration and a long, flat landing distribute the movement
// across the available refreshes. Overview retains its original spring.
func switchEase(p float64) float64 {
	p = max(0, min(1, p))
	return p*p*(3-2*p) + .85*p*(1-p)*(1-p)
}

// Optional local timing only. Never include window titles or image content.
var sampleFile = os.Getenv("YOLO_STAGE_TIMINGS")
var samplesLeft = 10

type tripSample struct {
	first, last time.Time
	count, late int
	longest     time.Duration
}

func (s *tripSample) tick(now time.Time, p float64) {
	if sampleFile == "" || samplesLeft == 0 || now.Equal(s.last) {
		return
	}
	if s.count == 0 {
		s.first = now
	} else {
		gap := now.Sub(s.last)
		s.longest = max(s.longest, gap)
		if gap > 25*time.Millisecond {
			s.late++
		}
	}
	s.count++
	s.last = now
	if p < 1 {
		return
	}
	samplesLeft--
	line := fmt.Sprintf("frames=%d span_ms=%.1f max_gap_ms=%.1f over25ms=%d\n", s.count, now.Sub(s.first).Seconds()*1000, s.longest.Seconds()*1000, s.late)
	go func() {
		f, err := os.OpenFile(sampleFile, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0600)
		if err == nil {
			defer f.Close()
			_, _ = f.WriteString(line)
		}
	}()
}

// A normal refresh uses the actual timestamp. Spread an occasional late
// refresh across its neighbours, without accumulating latency on slow GPUs.
type flightClock struct {
	last time.Time
	debt time.Duration
}

func (c *flightClock) advance(now time.Time) time.Time {
	if !c.last.IsZero() {
		dt := now.Sub(c.last)
		if dt <= 0 {
			return c.last.Add(-c.debt)
		}
		const budget = 21 * time.Millisecond
		if dt > budget {
			c.debt = min(12*time.Millisecond, c.debt+dt-budget)
		} else {
			c.debt -= min(c.debt, 2*time.Millisecond, budget-dt, dt/4)
		}
	}
	c.last = now
	return now.Add(-c.debt)
}
