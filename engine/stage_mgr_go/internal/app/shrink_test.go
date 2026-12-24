package app

import (
	"bytes"
	"image"
	"testing"
)

func TestPackedShrink(t *testing.T) {
	for _, size := range []int{1, 7, 8, 9, 24, 63, 64, 73} {
		src := image.NewRGBA(image.Rect(0, 0, size+11, size+9))
		for i := range src.Pix {
			src.Pix[i] = byte((i*199 + i/7) % 256)
		}
		img := src.SubImage(image.Rect(2, 3, size+2, size+3)).(*image.RGBA)
		for f := 1; f <= 8; f++ {
			if !bytes.Equal(shrinkBy(img, f).Pix, baselineShrink(img, f).Pix) {
				t.Fatalf("size=%d factor=%d", size, f)
			}
		}
	}
}

func BenchmarkSilkShrink(b *testing.B) {
	img := image.NewRGBA(image.Rect(0, 0, 600, 400))
	for i := range img.Pix {
		img.Pix[i] = byte(i * 7)
	}
	for _, v := range []struct {
		name string
		fn   func(*image.RGBA, int) *image.RGBA
	}{{"original", baselineShrink}, {"packed", shrinkBy}} {
		b.Run(v.name, func(b *testing.B) {
			for b.Loop() {
				v.fn(img, 8)
			}
		})
	}
}

func baselineShrink(img *image.RGBA, f int) *image.RGBA {
	w, h := img.Rect.Dx(), img.Rect.Dy()
	if f <= 1 {
		out := image.NewRGBA(image.Rect(0, 0, w, h))
		for y := 0; y < h; y++ {
			copy(out.Pix[y*out.Stride:], img.Pix[y*img.Stride:y*img.Stride+w*4])
		}
		return out
	}
	sw, sh := (w+f-1)/f, (h+f-1)/f
	out := image.NewRGBA(image.Rect(0, 0, sw, sh))
	for y := 0; y < sh; y++ {
		for x := 0; x < sw; x++ {
			var sum [4]int
			n := 0
			for yy := y * f; yy < min((y+1)*f, h); yy++ {
				p := img.Pix[yy*img.Stride+x*f*4:]
				for xx := x * f; xx < min((x+1)*f, w); xx++ {
					o := (xx - x*f) * 4
					sum[0] += int(p[o])
					sum[1] += int(p[o+1])
					sum[2] += int(p[o+2])
					sum[3] += int(p[o+3])
					n++
				}
			}
			o := y*out.Stride + x*4
			for i := range sum {
				out.Pix[o+i] = uint8((sum[i] + n/2) / n)
			}
		}
	}
	return out
}
