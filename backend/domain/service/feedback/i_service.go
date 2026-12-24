package feedbacksvciface

import (
	"github.com/google/uuid"

	feedbackmodel "github.com/sunibgram/domain/model/feedback"
)

type IFeedbackService interface {
	Create(userID uint, fType, body string) (uuid.UUID, error)
	List(fType, status string, page, limit int) ([]feedbackmodel.Feedback, int64, error)
	UpdateStatus(id uuid.UUID, status string) error
	Delete(id uuid.UUID) error
}
