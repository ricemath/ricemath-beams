package beams

// bracket is <x-a>^n, zero before a or for NaN, and one at a when n=0.
func bracket[T Float](x, a T, n uint32) T {
	if x >= a {
		u, r := x-a, T(1)
		for j := uint32(0); j < n; j++ {
			r *= u
		}
		return r
	}
	return 0
}
