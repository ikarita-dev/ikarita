package plan

// Steps gives the number of each step of a test.
func Steps(count int) []int {
	steps := make([]int, count)
	for i := range steps {
		steps[i] = i
	}
	return steps
}
