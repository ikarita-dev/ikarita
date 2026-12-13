// Package sync copies the product list of the supplier into the shop each night.
package sync

// Plan is the work of one night: the names of the products to add and to
// remove.
type Plan struct {
	Add    []string
	Remove []string
}

// Empty says if the plan has no work.
func (p Plan) Empty() bool {
	return len(p.Add) == 0 && len(p.Remove) == 0
}
