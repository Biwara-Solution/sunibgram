package feedbackrepo

import (
	"errors"

	"github.com/google/uuid"
	"gorm.io/gorm"

	feedbackmodel "github.com/sunibgram/domain/model/feedback"
	feedbackrepoiface "github.com/sunibgram/domain/repository/feedback"
)

type feedbackRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
}

func NewFeedbackRepository(writeDB, readDB *gorm.DB) feedbackrepoiface.IFeedbackRepository {
	return &feedbackRepository{writeDB: writeDB, readDB: readDB}
}

func (r *feedbackRepository) Save(f *feedbackmodel.Feedback) error {
	return r.writeDB.Create(f).Error
}

func (r *feedbackRepository) FindAll(filter feedbackrepoiface.ListFilter) ([]feedbackmodel.Feedback, int64, error) {
	q := r.readDB.Model(&feedbackmodel.Feedback{})
	if filter.Type != "" {
		q = q.Where("type = ?", filter.Type)
	}
	if filter.Status != "" {
		q = q.Where("status = ?", filter.Status)
	}

	var total int64
	if err := q.Count(&total).Error; err != nil {
		return nil, 0, err
	}

	var items []feedbackmodel.Feedback
	err := q.Preload("User").
		Order("created_at DESC, id").
		Offset((filter.Page - 1) * filter.Limit).
		Limit(filter.Limit).
		Find(&items).Error
	return items, total, err
}

func (r *feedbackRepository) UpdateStatus(id uuid.UUID, status string) error {
	return oneRow(r.writeDB.Model(&feedbackmodel.Feedback{}).Where("id = ?", id).Update("status", status))
}

func (r *feedbackRepository) Delete(id uuid.UUID) error {
	return oneRow(r.writeDB.Delete(&feedbackmodel.Feedback{}, "id = ?", id))
}

func oneRow(result *gorm.DB) error {
	if result.Error == nil && result.RowsAffected == 0 {
		return errors.New("feedback not found")
	}
	return result.Error
}
