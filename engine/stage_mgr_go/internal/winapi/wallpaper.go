//go:build windows

package winapi

import (
	"sync/atomic"
	"syscall"
	"unsafe"
)

type clickPair struct {
	down, first           Point
	at, firstAt, interval uint32
	dx, dy                int32
	pressed, armed        bool
}

func (c *clickPair) near(p, q Point) bool {
	return p.X-q.X <= c.dx && q.X-p.X <= c.dx && p.Y-q.Y <= c.dy && q.Y-p.Y <= c.dy
}

func (c *clickPair) feed(msg uintptr, p Point, at uint32) bool {
	switch msg {
	case wmLButtonDown:
		c.down, c.at, c.pressed = p, at, true
	case 0x200: // cancel drags even when they return to the starting point
		if c.pressed && !c.near(p, c.down) {
			c.pressed, c.armed = false, false
		}
	case wmLButtonUp:
		ok := c.pressed && c.near(p, c.down) && at-c.at <= c.interval
		c.pressed = false
		if ok && c.armed && c.at-c.firstAt <= c.interval && c.near(c.first, c.down) {
			c.armed = false
			return true
		}
		c.armed, c.first, c.firstAt = ok, c.down, c.at
	default:
		c.armed, c.pressed = false, false
	}
	return false
}

type wallpaperListener struct {
	clickPair
	notify func(Point, Point)
}

var wallpaper atomic.Pointer[wallpaperListener]
var wallpaperCallback = syscall.NewCallback(func(code, msg uintptr, m *msllHookStruct) uintptr {
	if int32(code) == hcAction && m.Flags&llmhfInjected == 0 {
		if w := wallpaper.Load(); w != nil && w.feed(msg, m.Pt, m.Time) {
			w.notify(w.first, m.Pt)
		}
	}
	r, _, _ := procCallNextHookEx.Call(0, code, msg, uintptr(unsafe.Pointer(m)))
	return r
})

// Never consume input. All shell queries run outside the input thread.
func HookWallpaperPair(fn func(Point, Point)) (func(), error) {
	interval, _, _ := user32.NewProc("GetDoubleClickTime").Call()
	x, _, _ := procGetSystemMetrics.Call(36)
	y, _, _ := procGetSystemMetrics.Call(37)
	w := &wallpaperListener{clickPair: clickPair{interval: uint32(interval), dx: int32(x) / 2, dy: int32(y) / 2}, notify: fn}
	return runHook(whMouseLL, wallpaperCallback, func() { wallpaper.Store(w) }, func() { wallpaper.Store(nil) })
}

// Desktop icons are selected by the first click. A timed-out shell is not blank.
func BlankWallpaper(p Point) bool {
	raw, _, _ := procWindowFromPoint.Call(uintptr(*(*uint64)(unsafe.Pointer(&p))))
	switch ClassName(HWND(raw)) {
	case "WorkerW", "Progman", "SHELLDLL_DefView":
		return true
	case "SysListView32":
		var selected uintptr
		ok, _, _ := procSendMessageTimeoutW.Call(raw, 0x1032, 0, 0, smtoAbortIfHung, 25, uintptr(unsafe.Pointer(&selected)))
		return ok != 0 && selected == 0
	}
	return false
}
