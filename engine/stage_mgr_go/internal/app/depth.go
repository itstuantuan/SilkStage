package app

import "math"

// A common vanishing point pulls the far edges of the upper and lower
// cards toward the centre of the strip. Range is limited for long lists.
func stripAxis(slot, count int) float32 {
	if count <= 1 {
		return 0
	}
	// Using slots keeps the projection stable while the entire list slides.
	slope := float32(.46)
	if count == 2 {
		slope = .23
	}
	return max(-1.45, min(1.45, float32(count-1-2*slot)*slope))
}

// Fly on two distinct planes. Translation is measured from the centre,
// so the outgoing window recedes before travelling to the strip and the
// incoming one travels past it before opening to its full size.
func (f *flight) depthPose(e float64) pose {
	a, b := f.from, f.to
	if e <= 0 {
		return a
	}
	if e >= 1 {
		return b
	}
	p := lerpPose(a, b, e)
	if f.fadeIn || f.fadeOut || a.w <= 0 || b.w <= 0 || (a.tilt == 0 && b.tilt == 0) {
		return p
	}
	distance := math.Abs(a.w-b.w) / max(a.w, b.w)
	if distance < 0.04 {
		return p
	}
	blend := 4 * e * (1 - e) * distance
	// Merge back into the exact geometry at both ends, including reversal.
	cx, cy := p.x+p.w/2, p.y+p.h/2
	if f.lands {
		cx += 0.085 * blend * (b.x + b.w/2 - a.x - a.w/2)
		cy += 0.085 * blend * (b.y + b.h/2 - a.y - a.h/2)
		p.tilt *= float32(1 - .65*e)
	} else {
		cx -= 0.12 * blend * (b.x + b.w/2 - a.x - a.w/2)
		cy -= 0.12 * blend * (b.y + b.h/2 - a.y - a.h/2)
		p.tilt += float32(.24*blend) * (b.tilt - a.tilt)
	}
	// Keep the front plane broad, drawing the rear window away earlier.
	shrink := 1 - .255*blend
	if f.lands {
		shrink = 1 + .105*blend
	}
	p.w *= shrink
	p.h *= shrink
	p.x = cx - p.w/2
	p.y = cy - p.h/2
	return p
}

// Lengthen the lens for large stills, keeping 4K windows from folding
// excessively. Resting cards keep the same projection as the strip.
func flightLens(width float32) float32 { return max(cardPerspective, 2.20*width) }
