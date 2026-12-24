package app

import (
	"time"

	"github.com/e1roy/stage_manager_for_windows/internal/winapi"
	"github.com/egoist/mygo"
)

// pacer asks a window for its frames no faster than DWM composes them.
// MyGo hands a window that animates a frame as soon as it asks for one: the
// flight layer, over a whole 5K display, drew some 400 a second, millions
// of pixels each, for a display showing 60 or 120, and the GPU, busy with
// frames nobody saw, was late with those that were seen. A frame is asked
// for once DWM has composed the last one (DwmFlush), as MyGo itself paces
// the frames it draws in memory. The windows that animate over a whole
// display, the flight layers and the overview, ask for their frames here
// rather than with Context.AnimationFrame.
type pacer struct{ waiting bool }

// All windows share one compositor fence. Only the UI thread touches
// composition. A hung driver can leave at most one flush outstanding.
var composition <-chan struct{}

func nextPass(flush func()) <-chan struct{} {
	select {
	case <-composition:
		composition = nil
	default:
	}
	if composition == nil {
		ch := make(chan struct{})
		composition = ch
		go func() { flush(); close(ch) }()
	}
	return composition
}

// DWM supplies the actual cadence. Guard against immediate returns on
// remote desktops, while allowing 120/144/165/240 Hz displays to advance.
const paceMin = time.Second / 240
const paceMax = time.Second / 60

func (p *pacer) frame(win *mygo.Window) {
	if p.waiting {
		return
	}
	p.waiting = true
	start := time.Now()
	flushed := nextPass(winapi.DwmFlush)
	go func() {
		timer := time.NewTimer(paceMax)
		select {
		case <-flushed:
			timer.Stop()
		case <-timer.C:
		}
		if d := paceMin - time.Since(start); d > 0 {
			time.Sleep(d)
		}
		mygo.RunOnMain(func() {
			p.waiting = false
			win.Invalidate()
		})
	}()
}
