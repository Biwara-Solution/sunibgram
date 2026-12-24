package threadmodel

import (
	"time"

	usermodel "github.com/sunibgram/domain/model/user"
)

// Reaction is what one person did with a post.
type Reaction struct {
	UserID   uint
	Liked    bool
	Reposted bool
	At       time.Time
	User     usermodel.User `gorm:"-"`
}
