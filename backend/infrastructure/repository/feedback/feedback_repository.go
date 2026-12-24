package feedbackrepo

import (
	"errors"

	"github.com/google/uuid"
	"gorm.io/gorm"

	feedbackmodel "github.com/sunibgram/domain/model/feedback"
	feedbackrepoiface "github.com/sunibgram/domain/repository/feedback"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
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
	if filter.Query != "" {
		like := infrarepoShared.LikePattern(filter.Query)
		q = q.Where("body ILIKE ? OR user_id IN (SELECT user_id FROM users WHERE user_name ILIKE ?)", like, like)
	}
	q = q.Session(&gorm.Session{})

	var total int64
	if err := q.Count(&total).Error; err != nil {
		return nil, 0, err
	}

	var items []feedbackmodel.Feedback
	err := q.Preload("User").
		Order("status <> 'open', CASE WHEN status = 'open' THEN created_at END, created_at DESC, id").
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
