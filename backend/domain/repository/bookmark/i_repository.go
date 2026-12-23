package bookmarkrepoiface

import (
	bookmarkmodel "github.com/sunibgram/domain/model/bookmark"
)

type IBookmarkRepository interface {
	Save(bookmark *bookmarkmodel.Bookmark) error
	Delete(userID, threadID uint) error
	Exists(userID, threadID uint) (bool, error)
}
