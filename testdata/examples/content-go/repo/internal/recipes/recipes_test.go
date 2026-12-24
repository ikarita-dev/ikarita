package recipes

import (
	"os"
	"testing"
)

func TestShow(t *testing.T) {
	os.ReadFile("samples/bread.md")
}
