package reportsvciface

import (
	"context"

	"github.com/google/uuid"

	reportmodel "github.com/sunibgram/domain/model/report"
)

type IReportService interface {
	Create(reporterID uint, reportedUserID, reportedPostID *uint, violationID uuid.UUID, explanation string) error

	// For admins of the app.
	List(status, query string, page, limit int) ([]reportmodel.Item, int64, error)
	Get(id uuid.UUID) (*reportmodel.Detail, error)
	SetStatus(id uuid.UUID, adminID uint, status string) error
	// RemovePost deletes the reported post, closes every open report about it and tells the author.
	RemovePost(ctx context.Context, id uuid.UUID, adminID uint) error
}
