package app

import (
	"github.com/e1roy/stage_manager_for_windows/internal/catalog"
	"github.com/e1roy/stage_manager_for_windows/internal/winapi"
	"time"
)

// A browser can reapply its maximized bounds during or after a switch.
// Check the live stage before correcting a stale location event.
func (a *App) correctBackground(windows []catalog.Window) {
	if !a.ready || a.quitting || !a.settings.HideInactive || a.peek != 0 || a.drag != nil || len(a.minimizing) != 0 || len(a.queued) != 0 {
		return
	}
	for _, w := range windows {
		if !a.park.IsParked(w.HWND) || w.HWND == a.fg.h {
			continue
		}
		d := a.displayOf(w)
		if d == nil || !a.managed(d) || d.model.OnStage(w.App) {
			continue
		}
		if pid, _ := winapi.ProcessID(w.HWND); pid == w.PID {
			if a.park.CorrectMaximized(w.HWND) {
				// Location notifications can arrive during a flight or not at
				// all. Check the current stage again, not the departure list.
				after(180*time.Millisecond, func() {
					if !a.busy() {
						a.correctBackground(a.windows)
					}
				})
			}
		}
	}
}

// The first foreground notification can be missed. Only follow an actual
// focus change to a parked app, never an intentional clear (Win+D).
func (a *App) recoverMissedSwitch() bool {
	if !a.settings.HideInactive || a.drag != nil || a.fg.h != 0 || a.fg.timer != nil || len(a.queued) != 0 {
		return false
	}
	fg := winapi.Foreground()
	if fg == 0 || fg == a.fg.prev || !a.park.IsParked(fg) || winapi.IsIconic(fg) {
		return false
	}
	w, ok := a.listed(fg)
	if !ok || !w.Foreground {
		return false
	}
	d := a.displayOf(w)
	if d == nil || !a.managed(d) || d.model.Empty() || d.model.OnStage(w.App) || d.model.Settling(time.Now()) {
		return false
	}
	a.onForeground(fg)
	return true
}
