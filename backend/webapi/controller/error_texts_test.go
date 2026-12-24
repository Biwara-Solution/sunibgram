package controller_test

import (
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// The app looks up an error by its exact sentence. A sentence that no Go file has any more would
// leave people with a general text and no failing check.
func TestTheAppKnowsOnlySentencesThatExist(t *testing.T) {
	app, err := os.ReadFile("../../../frontend/lib/errorText.ts")
	if os.IsNotExist(err) {
		t.Skip("the frontend is not next to the backend")
	} else if err != nil {
		t.Fatal(err)
	}
	var code strings.Builder
	if err := filepath.WalkDir("../..", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() || !strings.HasSuffix(path, ".go") || strings.HasSuffix(path, "_test.go") {
			return err
		}
		b, err := os.ReadFile(path)
		code.Write(b)
		return err
	}); err != nil {
		t.Fatal(err)
	}
	made := regexp.MustCompile(`\d+ MB`) // "file must be %d MB or less"
	found := 0
	for _, m := range regexp.MustCompile(`(?m)^  (?:'([^']+)'|"([^"]+)"|(\w+)): ['"]`).FindAllStringSubmatch(string(app), -1) {
		key := m[1] + m[2] + m[3]
		found++
		if !strings.Contains(code.String(), `"`+key+`"`) && !strings.Contains(code.String(), `"`+made.ReplaceAllString(key, "%d MB")+`"`) {
			t.Errorf("no Go file says %q", key)
		}
	}
	if found < 40 {
		t.Errorf("read only %d sentences from errorText.ts", found)
	}
}
