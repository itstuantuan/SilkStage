package app

import (
	"math"
	"testing"
)

func TestDepthSwitch(t *testing.T) {
	for _, side := range []float32{-1, 1} {
		small := pose{x: 12, y: 20, w: 160, h: 90, tilt: 24 * side, axis: 1.2}
		big := pose{x: 400, y: 110, w: 2200, h: 1237.5}
		in := flight{from: small, to: big, lands: true}
		out := flight{from: big, to: small}
		if in.at(.5).w <= out.at(.5).w {
			t.Fatal("depth order")
		}
		for _, f := range []*flight{&in, &out} {
			if f.at(0) != f.from || f.at(1) != f.to {
				t.Fatal("endpoint")
			}
			last := f.from
			for i := 1; i <= 100; i++ {
				p := f.at(float64(i) / 100)
				if math.Abs(p.w/p.h-16./9) > 1e-6 || (f.lands && p.w < last.w) || (!f.lands && p.w > last.w) || p.tilt*side < 0 {
					t.Fatal("geometry", i, p)
				}
				if i == 50 {
					r := flight{from: p, to: f.from, lands: !f.lands}
					if r.at(0) != p || r.at(1) != f.from {
						t.Fatal("turnaround")
					}
				}
				last = p
			}
		}
		out.fadeOut = true
		if out.at(.4) != lerpPose(big, small, .4) {
			t.Fatal("system fade")
		}
	}
	if stripAxis(0, 4) <= 0 || stripAxis(3, 4) != -stripAxis(0, 4) || stripAxis(1, 3) != 0 || stripAxis(0, 0) != 0 {
		t.Fatal("vanishing point")
	}
}
