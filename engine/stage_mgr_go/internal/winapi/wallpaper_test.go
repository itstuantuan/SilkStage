//go:build windows

package winapi

import "testing"

func TestWallpaperPair(t *testing.T) {
	p := Point{100, 50}
	for _, v := range []struct {
		name       string
		delay      uint32
		offset     int32
		drag, want bool
	}{
		{"double", 230, 1, false, true}, {"late", 501, 0, false, false}, {"far", 140, 6, false, false}, {"drag", 180, 0, true, false},
	} {
		c := clickPair{interval: 500, dx: 2, dy: 2}
		c.feed(wmLButtonDown, p, 0)
		if c.feed(wmLButtonUp, p, 40) {
			t.Fatal("single")
		}
		q := Point{100 + v.offset, 50}
		c.feed(wmLButtonDown, q, v.delay)
		if v.drag {
			c.feed(0x200, Point{110, 50}, v.delay+10)
		}
		if c.feed(wmLButtonUp, q, v.delay+30) != v.want {
			t.Fatal(v.name)
		}
	}
}
