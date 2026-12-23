package bookmarkcollectionrepoiface

import (
	bookmarkcollectionmodel "github.com/sunibgram/domain/model/bookmark_collection"
)

type IBookmarkCollectionRepository interface {
	Create(collection *bookmarkcollectionmodel.BookmarkCollection) error
	Update(collectionID uint, name string, description *string) error
	Delete(collectionID uint) error
	FindByID(collectionID uint) (*bookmarkcollectionmodel.BookmarkCollection, error)
	// FindByUserID marks the collections that hold the post. Without one, postID is 0.
	FindByUserID(userID, postID uint) ([]bookmarkcollectionmodel.BookmarkCollection, error)
	CountByUserID(userID uint) (int64, error)
	ExistsByUserAndName(userID uint, name string, excludeID uint) (bool, error)

	AddItem(item *bookmarkcollectionmodel.BookmarkCollectionItem) error
	RemoveItem(collectionID, threadID uint) error
	CountSaved(userID uint) (int64, error)
}
