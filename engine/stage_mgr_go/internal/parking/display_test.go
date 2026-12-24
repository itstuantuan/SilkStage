//go:build windows

package parking

import (
	"runtime"
	"testing"

	"github.com/e1roy/stage_manager_for_windows/internal/winapi"
)

func TestDisplayChangeWhileCapturing(t *testing.T) {
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	s := New(t.TempDir())
	h := hiddenWindow(t)
	defer destroyWindow(h)
	old := winapi.WindowRect(h)
	// Simulate a capture on the managed side and a snap to the other side
	// before the callback. Use real HWNDs even on single-monitor builders.
	s.Manages = func(r winapi.Rect) bool { return r.Left < 350 }
	winapi.Move(h, 400, old.Top)
	snap := winapi.WindowRect(h)
	if snap.Left != 400 || s.Park(h) || s.IsParked(h) || winapi.WindowRect(h) != snap {
		t.Fatal("stale capture took window from disabled display")
	}
	winapi.Move(h, old.Left, old.Top)
	if !s.Park(h) {
		t.Fatal("managed park refused")
	}
	s.Rehome(h, snap)
	if r, _ := s.Home(h); r != old {
		t.Fatal("rehome into disabled display")
	}
	s.Unpark(h)
	if winapi.WindowRect(h) != old {
		t.Fatal("normal return failed")
	}
}

func TestReleaseUnmanaged(t *testing.T) {
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	s := New(t.TempDir())
	h, other := hiddenWindow(t), hiddenWindow(t)
	defer destroyWindow(h)
	defer destroyWindow(other)
	winapi.Move(h, 400, 100)
	home := winapi.WindowRect(h)
	fg := winapi.Foreground()
	if !s.Park(h) || !s.Park(other) || winapi.OnAnyMonitor(winapi.WindowRect(h)) {
		t.Fatal("setup")
	}
	defer s.RestoreAll()
	s.Manages = func(r winapi.Rect) bool { return r.Left < 350 }
	if !s.ReleaseUnmanaged() || s.IsParked(h) || winapi.WindowRect(h) != home || winapi.Foreground() != fg {
		t.Fatal("wrong return position or focus")
	}
	if !s.IsParked(other) || s.ReleaseUnmanaged() || winapi.OnAnyMonitor(winapi.WindowRect(other)) {
		t.Fatal("managed window changed")
	}
	entries, err := readJournal(s.journal)
	if err != nil || len(entries) != 1 || entries[0].Handle != uint64(other) {
		t.Fatal("unexpected journal", err)
	}
}

func TestReleaseSkipsReusedHandle(t *testing.T) {
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	s := New(t.TempDir())
	h := hiddenWindow(t)
	defer destroyWindow(h)
	before := winapi.WindowRect(h)
	pid, _ := winapi.ProcessID(h)
	s.parked[h] = parked{pid: pid + 1, Home: before.Offset(200, 0)}
	s.Manages = func(winapi.Rect) bool { return false }
	if !s.ReleaseUnmanaged() || s.IsParked(h) || winapi.WindowRect(h) != before {
		t.Fatal("moved a new owner's window")
	}
}
