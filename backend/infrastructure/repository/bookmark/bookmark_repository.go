package bookmarkrepo

import (
	"context"

	"gorm.io/gorm"

	bookmarkmodel "github.com/sunibgram/domain/model/bookmark"
	bookmarkrepoiface "github.com/sunibgram/domain/repository/bookmark"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

type BookmarkRepository struct {
	base *infrarepoShared.InteractionRepo
}

func NewBookmarkRepository(writeDB, readDB *gorm.DB, c *cache.Cache) bookmarkrepoiface.IBookmarkRepository {
	return &BookmarkRepository{
		base: infrarepoShared.NewInteractionRepo(writeDB, readDB, c, "bookmarks"),
	}
}

func (r *BookmarkRepository) Save(bookmark *bookmarkmodel.Bookmark) error {
	added, err := r.base.Add(bookmark, bookmark.ThreadID, "bookmark_count")
	if err != nil || !added {
		return err
	}
	infrarepoShared.ForgetPosts(context.Background(), r.base.Cache, bookmark.ThreadID)
	return nil
}

func (r *BookmarkRepository) Delete(userID, threadID uint) error {
	removed, err := r.base.Remove(userID, threadID, &bookmarkmodel.Bookmark{}, "bookmark_count")
	if err != nil || !removed {
		return err
	}
	infrarepoShared.ForgetPosts(context.Background(), r.base.Cache, threadID)
	return nil
}

func (r *BookmarkRepository) Exists(userID, threadID uint) (bool, error) {
	return r.base.Exists(userID, threadID, &bookmarkmodel.Bookmark{})
}
