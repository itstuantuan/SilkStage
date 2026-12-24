package app

import "testing"

func TestLensAndFade(t *testing.T) {
	z, _ := lensTargets(0, 140, 90, true, true)
	near, down := lensTargets(105, 140, 90, false, true)
	far, _ := lensTargets(210, 140, 90, false, true)
	_, up := lensTargets(-105, 140, 90, false, true)
	if z <= 1 || z*140 > 156.01 || near >= far || far >= 1 || down <= 0 || up != -down {
		t.Fatal(z, near, far, down, up)
	}
	if z, d := lensTargets(123, 140, 90, false, false); z != 1 || d != 0 {
		t.Fatal(z, d)
	}
	if gentleFade(-1) != 0 || gentleFade(2) != 1 || gentleFade(.5) != .5 {
		t.Fatal("fade bounds")
	}
	for i := 1; i <= 100; i++ {
		if gentleFade(float64(i)/100) < gentleFade(float64(i-1)/100) {
			t.Fatal(i)
		}
	}
}
