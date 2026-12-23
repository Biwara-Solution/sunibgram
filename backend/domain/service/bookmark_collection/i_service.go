package bookmarkcollectionsvciface

import (
	"context"

	bookmarkcollectionmodel "github.com/sunibgram/domain/model/bookmark_collection"
	threadmodel "github.com/sunibgram/domain/model/thread"
)

type IBookmarkCollectionService interface {
	Create(userID uint, name string, description *string) (*bookmarkcollectionmodel.BookmarkCollection, error)
	Update(userID, collectionID uint, name string, description *string) error
	Delete(userID, collectionID uint) error
	// ListMine also returns how many posts the person saved in all. postID may be 0.
	ListMine(userID, postID uint) ([]bookmarkcollectionmodel.BookmarkCollection, int64, error)
	GetMine(userID, collectionID uint) (*bookmarkcollectionmodel.BookmarkCollection, error)

	// AddThread saves the post first when it was not saved yet.
	AddThread(userID, collectionID, threadID uint) error
	RemoveThread(userID, collectionID, threadID uint) error
	ListThreads(ctx context.Context, userID, collectionID uint, cursor string, limit int) (*threadmodel.Page, error)
}
