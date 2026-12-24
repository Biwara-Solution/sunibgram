package feedbackrepoiface

import (
	"github.com/google/uuid"

	feedbackmodel "github.com/sunibgram/domain/model/feedback"
)

type ListFilter struct {
	Type   string
	Status string
	Page   int
	Limit  int
}

type IFeedbackRepository interface {
	Save(f *feedbackmodel.Feedback) error
	FindAll(filter ListFilter) ([]feedbackmodel.Feedback, int64, error)
	UpdateStatus(id uuid.UUID, status string) error
	Delete(id uuid.UUID) error
}
