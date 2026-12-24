package controller_test

import (
	"io/fs"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

// These files use infrastructure directly: rate limits, sessions, the email client and the cache of
// photos. Take a file off the list when it no longer does. Never add one.
var usesInfrastructure = []string{
	"application/usecase/auth/auth_service.go",
	"application/usecase/email/email_service.go",
	"application/usecase/verification/verification_service.go",
	"webapi/controller/_shared/posts.go",
	"webapi/controller/feedback/feedback_controller.go",
	"webapi/middleware/auth_middleware.go",
	"webapi/middleware/once.go",
	"webapi/middleware/rate_limit.go",
	"webapi/router/auth/auth_routes.go",
	"webapi/router/router.go",
	"webapi/router/verification/verification_routes.go",
	"webapi/socket/socket.go",
	"webapi/utils/feed_builder.go",
}

func TestLayersOnlyUseTheDomain(t *testing.T) {
	var found []string
	for _, layer := range []string{"application", "domain", "webapi"} {
		if err := filepath.WalkDir(filepath.Join("../..", layer), func(path string, d fs.DirEntry, err error) error {
			if err != nil || d.IsDir() || !strings.HasSuffix(path, ".go") || strings.HasSuffix(path, "_test.go") {
				return err
			}
			b, err := os.ReadFile(path)
			if strings.Contains(string(b), `"github.com/sunibgram/infrastructure/`) {
				name, _ := filepath.Rel("../..", path)
				found = append(found, filepath.ToSlash(name))
			}
			return err
		}); err != nil {
			t.Fatal(err)
		}
	}
	slices.Sort(found)
	if !slices.Equal(found, usesInfrastructure) {
		t.Errorf("files that use infrastructure:\n%s\nthe list has:\n%s", strings.Join(found, "\n"), strings.Join(usesInfrastructure, "\n"))
	}
}
