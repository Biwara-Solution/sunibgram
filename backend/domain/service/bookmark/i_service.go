package bookmarksvciface

import (
	"context"

	threadmodel "github.com/sunibgram/domain/model/thread"
)

type IBookmarkService interface {
	Bookmark(userID, threadID uint) (uint, error)
	Unbookmark(userID, threadID uint) error
	GetMyBookmarks(ctx context.Context, userID uint, cursor string, limit int) (*threadmodel.Page, error)
}
