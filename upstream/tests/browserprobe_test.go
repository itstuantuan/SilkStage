//go:build windows && browserprobe

package parking

import (
	"runtime"
	"syscall"
	"testing"
	"unsafe"

	"github.com/e1roy/stage_manager_for_windows/internal/winapi"
)

// Run only on an isolated interactive desktop. The class is local to this
// process, and only this temporary window is moved.
func TestMaximizedBrowserReflow(t *testing.T) {
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	u := syscall.NewLazyDLL("user32.dll")
	module, _, _ := syscall.NewLazyDLL("kernel32.dll").NewProc("GetModuleHandleW").Call(0)
	name, _ := syscall.UTF16PtrFromString("Chrome_WidgetWin_1")
	wc := struct {
		Size, Style                              uint32
		Proc                                     uintptr
		ClassExtra, WindowExtra                  int32
		Instance, Icon, Cursor, Background, Menu uintptr
		Name                                     *uint16
		SmallIcon                                uintptr
	}{Instance: module, Name: name, Proc: u.NewProc("DefWindowProcW").Addr()}
	wc.Size = uint32(unsafe.Sizeof(wc))
	atom, _, err := u.NewProc("RegisterClassExW").Call(uintptr(unsafe.Pointer(&wc)))
	if atom == 0 {
		t.Fatal(err)
	}
	defer u.NewProc("UnregisterClassW").Call(atom, module)
	// WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, WS_VISIBLE | WS_MAXIMIZE | WS_OVERLAPPEDWINDOW.
	raw, _, err := u.NewProc("CreateWindowExW").Call(0x08000080, atom, 0, 0x11cf0000, 120, 120, 600, 400, 0, 0, module, 0)
	if raw == 0 {
		t.Fatal(err)
	}
	h := winapi.HWND(raw)
	defer destroyWindow(h)
	if !winapi.IsZoomed(h) || winapi.Foreground() == h {
		t.Fatal("test window must be maximized and in the background")
	}
	s := New(t.TempDir())
	home := winapi.WindowRect(h)
	check := func(want bool) {
		t.Helper()
		if on := winapi.OnAnyMonitor(winapi.WindowRect(h)); on != want {
			t.Fatalf("visible on monitor = %t, want %t", on, want)
		}
	}
	for i := 0; i < 5; i++ {
		if !s.Park(h) {
			t.Fatal("park")
		}
		check(false)
		s.Lift(h)
		check(true)
		if s.CorrectMaximized(h) {
			t.Fatal("interfered with taskbar preview")
		}
		s.Lower()
		check(false)
		reset := func() {
			if !winapi.SetWindowPos(h, 0, home.Left, home.Top, 0, 0, moveFlags) {
				t.Fatal("simulate browser reflow")
			}
			check(true)
		}
		reset()
		if !s.CorrectMaximized(h) {
			t.Fatal("missed reflow")
		}
		check(false)
		reset()
		if s.CorrectMaximized(h) {
			t.Fatal("retry loop")
		}
		s.Unpark(h)
		if s.CorrectMaximized(h) || winapi.WindowRect(h) != home || !winapi.IsZoomed(h) {
			t.Fatal("lost maximized home")
		}
	}
	if !s.Park(h) {
		t.Fatal("park before shutdown")
	}
	s.Close()
	s.RestoreAll()
	check(true)
}
