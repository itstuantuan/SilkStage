package app

import (
	"github.com/e1roy/stage_manager_for_windows/internal/settings"
	"github.com/e1roy/stage_manager_for_windows/internal/winapi"
	"github.com/egoist/mygo/ui"
	"testing"
	"time"
)

func TestLightCache(t *testing.T) {
	m := newMedia()
	s := settings.Default()
	s.LightFlights = true
	s.Quality = settings.Medium
	m.apply(s)
	if card, flight := m.dimensions(); card != 288 || flight != 720 || m.full || m.budget != 12<<20 {
		t.Fatal("unexpected light policy")
	}
	for i := 1; i <= 5; i++ {
		m.stills[winapi.HWND(i)] = &still{card: new(ui.Bitmap), fly: new(ui.Bitmap), flyBytes: 4 << 20, at: time.Unix(int64(i), 0)}
		m.flyBytes += 4 << 20
	}
	m.trim()
	if m.flyBytes != 12<<20 || m.stills[2].fly != m.stills[2].card || m.stills[3].fly == m.stills[3].card {
		t.Fatal("LRU eviction")
	}
	m.dropFlights()
	if m.flyBytes != 0 {
		t.Fatal("idle bytes")
	}
	for _, st := range m.stills {
		if st.fly != st.card || st.card == nil || st.flyBytes != 0 {
			t.Fatal("idle must retain cards only")
		}
	}
	s.LightFlights = false
	m.apply(s)
	if !m.full || m.budget != 384<<20 {
		t.Fatal("original quality mode")
	}
}

func TestIdleLayerGeneration(t *testing.T) {
	l := layer{lastHide: 2}
	if l.releasable(1) || !l.releasable(2) {
		t.Fatal("stale timeout")
	}
	for _, busy := range []layer{{shown: true}, {trip: &trip{}}, {drag: []flight{}}, {list: []flight{}}} {
		if busy.releasable(0) {
			t.Fatal("layer in use")
		}
	}
}
