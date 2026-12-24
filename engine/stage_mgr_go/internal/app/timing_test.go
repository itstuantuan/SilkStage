package app

import (
	"testing"
	"time"
)

func TestSwitchMotionAt60Hz(t *testing.T) {
	if flightTime != 314*time.Millisecond || fadeTime != 157*time.Millisecond {
		t.Fatal(flightTime, fadeTime)
	}
	step := float64(time.Second/60) / float64(flightTime)
	peak := 0.
	for i := 0; i <= 1000; i++ {
		p := float64(i) / 1000
		delta := switchEase(p+step) - switchEase(p)
		if delta < 0 {
			t.Fatal("reversed", p)
		}
		peak = max(peak, delta)
	}
	if switchEase(-.01) != 0 || switchEase(1.01) != 1 || peak > 1.37*step || switchEase(step) > .96*step || 1-switchEase(1-step) > 2.2*step*step {
		t.Fatal("velocity budget", peak)
	}
	t.Logf("first frame %.2f%% -> %.2f%%, peak step %.2f%%", 100*flightEase(1./(.52*60)), switchEase(step)*100, peak*100)
}

func TestFlightClock(t *testing.T) {
	var c flightClock
	start := time.Now()
	if c.advance(start) != start {
		t.Fatal("first frame")
	}
	at := func(ms int) time.Time { return start.Add(time.Duration(ms) * time.Millisecond) }
	for _, ms := range []int{16, 33, 50} {
		if c.advance(at(ms)) != at(ms) {
			t.Fatal("normal frame delayed")
		}
	}
	if c.advance(at(81)) != at(71) || c.advance(at(81)) != at(71) {
		t.Fatal("duplicate pass or long frame")
	}
	for i := 1; i <= 5; i++ {
		if c.advance(at(81+i*16)) != at(71+i*18) {
			t.Fatal("recovery", i)
		}
	}
	if c.advance(at(600)) != at(588) {
		t.Fatal("latency must be bounded")
	}
}
