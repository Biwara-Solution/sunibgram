package infrarepoShared

import (
	"gorm.io/gorm"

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

func (r *InteractionRepo) SaveRecord(record any) error {
	return r.WriteDB.Create(record).Error
}

func (r *InteractionRepo) DeleteRecord(userID, threadID uint, model any) error {
	return r.WriteDB.Where("user_id = ? AND thread_id = ?", userID, threadID).Delete(model).Error
}

func (r *InteractionRepo) Exists(userID, threadID uint, model any) (bool, error) {
	var exists bool
	err := r.ReadDB.Model(model).Select("1").Where("user_id = ? AND thread_id = ?", userID, threadID).Limit(1).Scan(&exists).Error
	return exists, err
}
