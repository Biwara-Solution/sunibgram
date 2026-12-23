package bookmarkrepo

import (
	"context"

	"gorm.io/gorm"

	bookmarkmodel "github.com/sunibgram/domain/model/bookmark"
	threadmodel "github.com/sunibgram/domain/model/thread"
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
	if err := r.base.SaveRecord(bookmark); err != nil {
		return err
	}
	r.base.WriteDB.Model(&threadmodel.Thread{}).Where("thread_id = ?", bookmark.ThreadID).
		UpdateColumn("bookmark_count", gorm.Expr("bookmark_count + 1"))
	infrarepoShared.ForgetPosts(context.Background(), r.base.Cache, bookmark.ThreadID)
	return nil
}

func (r *BookmarkRepository) Delete(userID, threadID uint) error {
	if err := r.base.DeleteRecord(userID, threadID, &bookmarkmodel.Bookmark{}); err != nil {
		return err
	}
	r.base.WriteDB.Model(&threadmodel.Thread{}).Where("thread_id = ?", threadID).
		UpdateColumn("bookmark_count", gorm.Expr("GREATEST(bookmark_count - 1, 0)"))
	infrarepoShared.ForgetPosts(context.Background(), r.base.Cache, threadID)
	return nil
}

func (r *BookmarkRepository) Exists(userID, threadID uint) (bool, error) {
	return r.base.Exists(userID, threadID, &bookmarkmodel.Bookmark{})
}
