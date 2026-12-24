package threadmodel

import usermodel "github.com/sunibgram/domain/model/user"

// Reaction is what one person did with a post.
type Reaction struct {
	UserID   uint
	Liked    bool
	Reposted bool
	User     usermodel.User `gorm:"-"`
}
