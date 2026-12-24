//go:build windows

package parking

import (
	"testing"

	"github.com/e1roy/stage_manager_for_windows/internal/winapi"
)

func TestDialogLandingFlags(t *testing.T) {
	want := uint32(homeFlags&^winapi.SwpNoRedraw | winapi.SwpNoCopyBits)
	if got := landingFlags("#32770"); got != want || got&winapi.SwpNoRedraw != 0 || got&winapi.SwpNoCopyBits == 0 {
		t.Errorf("dialog must repaint without copying stale pixels: flags=%#x", got)
	}
	for _, class := range []string{"Chrome_WidgetWin_1", "ApplicationFrameWindow", "CabinetWClass", ""} {
		if got := landingFlags(class); got != homeFlags {
			t.Errorf("changed landing behavior for %q: %#x", class, got)
		}
	}
}
