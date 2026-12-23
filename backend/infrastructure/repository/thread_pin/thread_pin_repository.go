package threadpinrepo

import (
	"errors"

	"gorm.io/gorm"

	threadpinmodel "github.com/sunibgram/domain/model/thread_pin"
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

func (r *ThreadPinRepository) Pin(pin *threadpinmodel.ThreadPin) error {
	if err := r.writeDB.Create(pin).Error; err != nil {
		return err
	}
	return nil
}

func (r *ThreadPinRepository) Unpin(userID, threadID uint) error {
	if err := r.writeDB.Where("user_id = ? AND thread_id = ?", userID, threadID).Delete(&threadpinmodel.ThreadPin{}).Error; err != nil {
		return err
	}
	return nil
}

func (r *ThreadPinRepository) ExistsPin(userID, threadID uint) (bool, error) {
	var count int64
	err := r.readDB.Model(&threadpinmodel.ThreadPin{}).
		Where("user_id = ? AND thread_id = ?", userID, threadID).
		Count(&count).Error
	return count > 0, err
}

func (r *ThreadPinRepository) FindPinnedByUserID(userID uint) (*threadpinmodel.ThreadPin, error) {
	var pin threadpinmodel.ThreadPin
	err := r.readDB.Where("user_id = ?", userID).First(&pin).Error
	if errors.Is(err, gorm.ErrRecordNotFound) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	return &pin, nil
}
