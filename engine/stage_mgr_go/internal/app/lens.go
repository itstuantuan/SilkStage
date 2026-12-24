package app

import (
	"github.com/egoist/mygo/ui"
	"math"
	"time"
)

var lensMotion = ui.Animation{Duration: 190 * time.Millisecond}

// Anchor at the outside edge. Reserve six DIPs for the shadow on a wide strip.
func lensTargets(dy, w, h float32, live, active bool) (float32, float32) {
	if live {
		return 1 + min(float32(.135), float32(stripPadRight-6)/max(w, 1)), 0
	}
	if !active || h <= 0 {
		return 1, 0
	}
	dist := float32(math.Abs(float64(dy))) / h
	if dist < .5 {
		return 1, 0
	}
	weight := float32(math.Exp(-.75 * float64(max(dist-1, 0))))
	shift := min(h*.075, 8) * weight
	if dy < 0 {
		shift = -shift
	}
	return 1 - .075*weight, shift
}

func gentleFade(t float64) float64 {
	t = max(0, min(1, t))
	return t * t * (3 - 2*t)
}
