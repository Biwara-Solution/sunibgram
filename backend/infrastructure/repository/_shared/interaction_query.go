package infrarepoShared

import (
	"gorm.io/gorm"
	"gorm.io/gorm/clause"

	threadmodel "github.com/sunibgram/domain/model/thread"
	"github.com/sunibgram/infrastructure/cache"
)

type InteractionRepo struct {
	WriteDB *gorm.DB
	ReadDB  *gorm.DB
	Cache   *cache.Cache
	table   string
}

func NewInteractionRepo(WriteDB, ReadDB *gorm.DB, c *cache.Cache, table string) *InteractionRepo {
	return &InteractionRepo{
		WriteDB: WriteDB,
		ReadDB:  ReadDB,
		Cache:   c,
		table:   table,
	}
}

// Add saves the record and counts it on the post, together. It reports false when it was already there.
func (r *InteractionRepo) Add(record any, threadID uint, column string) (bool, error) {
	added := false
	err := r.WriteDB.Transaction(func(tx *gorm.DB) error {
		result := tx.Clauses(clause.OnConflict{DoNothing: true}).Create(record)
		if result.Error != nil || result.RowsAffected == 0 {
			return result.Error
		}
		added = true
		return tx.Model(&threadmodel.Thread{}).Where("thread_id = ?", threadID).
			UpdateColumn(column, gorm.Expr(column+" + 1")).Error
	})
	return added && err == nil, err
}

// Remove is the opposite of Add. It reports false when there was nothing to remove.
func (r *InteractionRepo) Remove(userID, threadID uint, model any, column string) (bool, error) {
	removed := false
	err := r.WriteDB.Transaction(func(tx *gorm.DB) error {
		result := tx.Where("user_id = ? AND thread_id = ?", userID, threadID).Delete(model)
		if result.Error != nil || result.RowsAffected == 0 {
			return result.Error
		}
		removed = true
		return tx.Model(&threadmodel.Thread{}).Where("thread_id = ?", threadID).
			UpdateColumn(column, gorm.Expr("GREATEST("+column+" - 1, 0)")).Error
	})
	return removed && err == nil, err
}

func (r *InteractionRepo) Exists(userID, threadID uint, model any) (bool, error) {
	var exists bool
	err := r.ReadDB.Model(model).Select("1").Where("user_id = ? AND thread_id = ?", userID, threadID).Limit(1).Scan(&exists).Error
	return exists, err
}
