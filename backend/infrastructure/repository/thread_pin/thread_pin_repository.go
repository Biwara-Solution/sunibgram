package threadpinrepo

import (
	"gorm.io/gorm"

	threadpinrepoiface "github.com/sunibgram/domain/repository/thread_pin"
)

type ThreadPinRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
}

func NewThreadPinRepository(writeDB, readDB *gorm.DB) threadpinrepoiface.IThreadPinRepository {
	return &ThreadPinRepository{
		writeDB: writeDB,
		readDB:  readDB,
	}
}

func (r *ThreadPinRepository) Pin(userID, threadID uint) error {
	return r.writeDB.Exec(`
		INSERT INTO thread_pins (user_id, thread_id, created_at) VALUES (?, ?, now())
		ON CONFLICT (user_id) DO UPDATE SET thread_id = EXCLUDED.thread_id, created_at = EXCLUDED.created_at`,
		userID, threadID).Error
}

func (r *ThreadPinRepository) Unpin(userID, threadID uint) error {
	return r.writeDB.Exec("DELETE FROM thread_pins WHERE user_id = ? AND thread_id = ?", userID, threadID).Error
}

func (r *ThreadPinRepository) PinnedBy(userID uint) (uint, error) {
	var id uint
	err := r.readDB.Raw("SELECT thread_id FROM thread_pins WHERE user_id = ?", userID).Scan(&id).Error
	return id, err
}
