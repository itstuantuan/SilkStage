//go:build windows && dialogprobe

package parking

import (
	"github.com/e1roy/stage_manager_for_windows/internal/winapi"
	"runtime"
	"syscall"
	"testing"
	"unsafe"
)

// Run on an interactive desktop from the parking package. No user windows
// are moved. Simulate lost pixels before parking, then let just the child
// refresh itself as an installer progress control might.
func TestDialogPaintProbe(t *testing.T) {
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	user := syscall.NewLazyDLL("user32.dll")
	gdi := syscall.NewLazyDLL("gdi32.dll")
	create := user.NewProc("CreateWindowExW")
	makeWindow := func(className string, parent winapi.HWND, child bool) winapi.HWND {
		class, _ := syscall.UTF16PtrFromString(className)
		style, ex, x, y := uintptr(0x90000000), uintptr(0x08000080), uintptr(380), uintptr(410)
		if child {
			style, ex, x, y = 0x50000000, 0, 2, 2
		}
		if parent != 0 && !child {
			x += 130
		}
		width := uintptr(110)
		if child {
			width = 38
		}
		h, _, err := create.Call(ex, uintptr(unsafe.Pointer(class)), 0, style, x, y, width, 70, uintptr(parent), 0, 0, 0)
		if h == 0 {
			t.Fatal(err)
		}
		return winapi.HWND(h)
	}
	root := makeWindow("#32770", 0, false)
	defer destroyWindow(root)
	dialog := makeWindow("#32770", root, false)
	defer destroyWindow(dialog)
	child := makeWindow("STATIC", dialog, true)
	windows := []winapi.HWND{root, dialog, child}
	flush := func(h winapi.HWND) { user.NewProc("UpdateWindow").Call(uintptr(h)) }
	read := func(h winapi.HWND, black bool) uintptr {
		dc, _, _ := user.NewProc("GetDC").Call(uintptr(h))
		defer user.NewProc("ReleaseDC").Call(uintptr(h), dc)
		if black {
			gdi.NewProc("PatBlt").Call(dc, 0, 0, 110, 70, 0x42)
		}
		x := uintptr(78)
		if h == child {
			x = 6
		}
		color, _, _ := gdi.NewProc("GetPixel").Call(dc, x, 6)
		return color
	}
	s := New(t.TempDir())
	initial := map[winapi.HWND]uintptr{}
	for _, h := range windows {
		user.NewProc("RedrawWindow").Call(uintptr(h), 0, 0, 0x585)
		flush(h)
		initial[h] = read(h, false)
		if initial[h] == 0xffffffff || initial[h] == 0 {
			t.Skip("need a visible non-black dialog background")
		}
	}
	for i := 0; i < 40; i++ {
		for _, h := range windows {
			flush(h)
			if read(h, true) != 0 {
				t.Fatal("failed to set test background")
			}
		}
		if !s.Park(root) || !s.IsParked(dialog) {
			t.Fatal("both windows should park")
		}
		switch i % 4 {
		case 0:
			if !s.unpark(root) {
				t.Fatal("unpark failed")
			}
		case 1:
			s.RestoreAll()
		case 2:
			s.Lift(root)
		case 3:
			s.UnparkUnder(0, root)
		}
		s.Chase()
		user.NewProc("RedrawWindow").Call(uintptr(child), 0, 0, 5)
		for _, h := range windows {
			pending, _, _ := user.NewProc("GetUpdateRect").Call(uintptr(h), 0, 0)
			flush(h)
			c := read(h, false)
			t.Logf("pass %d %s(%x) update=%d color=%06x", i, winapi.ClassName(h), h, pending, c)
			if c != initial[h] {
				t.Errorf("window %x: got %x, want %x", h, c, initial[h])
			}
		}
		if i%4 == 2 {
			s.Lower()
			s.unpark(root)
		}
	}
}
