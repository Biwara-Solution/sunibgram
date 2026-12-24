package cacherepoiface

import (
	"context"
	"fmt"
	"time"
)

type ICacheRepository interface {
	ClearAll() error
	MGet(ctx context.Context, keys []string) (map[string][]byte, error)
	// FillMany keeps copies of what was read from the database, except what changed a moment ago.
	FillMany(ctx context.Context, entries map[string]any, ttl time.Duration) error
	// Forget drops copies after the database changed.
	Forget(ctx context.Context, keys ...string) error
}

// The names of the entries about one person that several packages read or drop.

func UserKey(userID uint) string    { return fmt.Sprintf("user:id:%d", userID) }
func ProfileKey(userID uint) string { return fmt.Sprintf("profile:user:%d", userID) }
func FacultyKey(userID uint) string { return fmt.Sprintf("userfaculty:user:%d", userID) }

// AvatarKey is the link of the profile photo, FacultyNameKey what a post shows about the faculty.
func AvatarKey(userID uint) string      { return fmt.Sprintf("user:%d:avatar", userID) }
func FacultyNameKey(userID uint) string { return fmt.Sprintf("user:meta:%d", userID) }
