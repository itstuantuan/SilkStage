//go:build windows

package parking

import (
	"github.com/e1roy/stage_manager_for_windows/internal/winapi"
	"testing"
)

func TestMusicParkingOnly(t *testing.T) {
	for _, exe := range []string{"QQMusic.exe", `C:\Apps\Tencent\qqmusic.EXE`} {
		if got := musicParkFlags(exe); got != moveFlags|winapi.SwpNoSendChanging {
			t.Errorf("music flags %x", got)
		}
	}
	for _, exe := range []string{"", "QQ.exe", "QQMusicHelper.exe", "OtherQQMusic.exe"} {
		if musicParkFlags(exe) != moveFlags {
			t.Errorf("affected %q", exe)
		}
	}
	for _, class := range []string{"TXGuiFoundation", "#32770", "Chrome_WidgetWin_1"} {
		if landingFlags(class)&winapi.SwpNoSendChanging != 0 {
			t.Errorf("changed restore behavior for %q", class)
		}
	}
}
