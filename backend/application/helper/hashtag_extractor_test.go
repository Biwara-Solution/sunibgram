package helper

import (
	"slices"
	"strings"
	"testing"
)

func TestExtractHashtags(t *testing.T) {
	long := strings.Repeat("a", 101)
	if got := ExtractHashtags("#Chess #binus #chess #" + long + " #kuliah"); !slices.Equal(got, []string{"binus", "chess", "kuliah"}) {
		t.Errorf("got %v", got)
	}
}
