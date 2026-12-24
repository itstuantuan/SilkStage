package app

import (
	"testing"
	"time"
)

func TestSilkFence(t *testing.T) {
	old := composition
	composition = nil
	defer func() { composition = old }()
	release := make(chan struct{})
	flush := func() { <-release }
	a := nextPass(flush)
	for i := 0; i < 50; i++ {
		if nextPass(flush) != a {
			t.Fatal("duplicate DWM wait")
		}
	}
	close(release)
	<-a
	if b := nextPass(flush); b == a {
		t.Fatal("stale frame")
	} else {
		<-b
	}
}
func TestSilkCadence(t *testing.T) {
	if paceMin > time.Second/165 || paceMax > time.Second/60 {
		t.Fatal("frame bounds")
	}
	if pollDelay(0) > 16*time.Millisecond || pollDelay(3*time.Second) < 3*activePoll {
		t.Fatal("idle cadence")
	}
}
