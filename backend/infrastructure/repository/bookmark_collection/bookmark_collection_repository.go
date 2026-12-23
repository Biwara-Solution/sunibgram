package bookmarkcollectionrepo

import (
	"time"

	"gorm.io/gorm"
	"gorm.io/gorm/clause"

	bookmarkcollectionmodel "github.com/sunibgram/domain/model/bookmark_collection"
	bookmarkcollectionrepoiface "github.com/sunibgram/domain/repository/bookmark_collection"
)

type bookmarkCollectionRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
}

func NewBookmarkCollectionRepository(writeDB, readDB *gorm.DB) bookmarkcollectionrepoiface.IBookmarkCollectionRepository {
	return &bookmarkCollectionRepository{writeDB: writeDB, readDB: readDB}
}

func (r *bookmarkCollectionRepository) Create(c *bookmarkcollectionmodel.BookmarkCollection) error {
	return r.writeDB.Create(c).Error
}

func (r *bookmarkCollectionRepository) Update(collectionID uint, name string, description *string) error {
	updates := map[string]any{
		"name":        name,
		"description": description,
		"updated_at":  time.Now(),
	}
	return r.writeDB.Model(&bookmarkcollectionmodel.BookmarkCollection{}).
		Where("id = ?", collectionID).Updates(updates).Error
}

func (r *bookmarkCollectionRepository) Delete(collectionID uint) error {
	return r.writeDB.Where("id = ?", collectionID).Delete(&bookmarkcollectionmodel.BookmarkCollection{}).Error
}

func (r *bookmarkCollectionRepository) FindByID(collectionID uint) (*bookmarkcollectionmodel.BookmarkCollection, error) {
	var c bookmarkcollectionmodel.BookmarkCollection
	if err := r.withCount(0).Where("id = ?", collectionID).First(&c).Error; err != nil {
		return nil, err
	}
	return &c, nil
}

func (r *bookmarkCollectionRepository) FindByUserID(userID, postID uint) ([]bookmarkcollectionmodel.BookmarkCollection, error) {
	var list []bookmarkcollectionmodel.BookmarkCollection
	err := r.withCount(postID).Where("user_id = ?", userID).
		Order("created_at DESC").Limit(bookmarkcollectionmodel.MaxCollectionsPerUser).Find(&list).Error
	return list, err
}

func (r *bookmarkCollectionRepository) withCount(postID uint) *gorm.DB {
	const items = "FROM bookmark_collection_items item WHERE item.collection_id = bookmark_collections.id"
	return r.readDB.Select("*, (SELECT count(*) "+items+") AS item_count, EXISTS (SELECT 1 "+items+" AND item.thread_id = ?) AS has_post", postID)
}

func (r *bookmarkCollectionRepository) CountSaved(userID uint) (int64, error) {
	var n int64
	err := r.readDB.Table("bookmarks").Where("user_id = ?", userID).Count(&n).Error
	return n, err
}

func (r *bookmarkCollectionRepository) CountByUserID(userID uint) (int64, error) {
	var n int64
	err := r.readDB.Model(&bookmarkcollectionmodel.BookmarkCollection{}).
		Where("user_id = ?", userID).Count(&n).Error
	return n, err
}

func (r *bookmarkCollectionRepository) ExistsByUserAndName(userID uint, name string, excludeID uint) (bool, error) {
	var exists bool
	q := r.readDB.Model(&bookmarkcollectionmodel.BookmarkCollection{}).
		Select("1").
		Where("user_id = ? AND name = ?", userID, name)
	if excludeID != 0 {
		q = q.Where("id <> ?", excludeID)
	}
	err := q.Limit(1).Scan(&exists).Error
	return exists, err
}

func (r *bookmarkCollectionRepository) AddItem(item *bookmarkcollectionmodel.BookmarkCollectionItem) error {
	return r.writeDB.Clauses(clause.OnConflict{DoNothing: true}).Create(item).Error
}

func (r *bookmarkCollectionRepository) RemoveItem(collectionID, threadID uint) error {
	return r.writeDB.Where("collection_id = ? AND thread_id = ?", collectionID, threadID).
		Delete(&bookmarkcollectionmodel.BookmarkCollectionItem{}).Error
}
