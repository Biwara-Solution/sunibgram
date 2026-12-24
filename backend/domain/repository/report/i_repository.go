package reportrepoiface

import (
	"github.com/google/uuid"

	reportmodel "github.com/sunibgram/domain/model/report"
)

type IReportRepository interface {
	Save(report *reportmodel.Report) error
	// IsOpen says whether this person already has a waiting report about the same post or person.
	IsOpen(report *reportmodel.Report) (bool, error)
	// List has the waiting reports first, from the oldest, and then the closed ones from the newest.
	List(status, query string, page, limit int) ([]reportmodel.Item, int64, error)
	FindItem(id uuid.UUID) (*reportmodel.Item, error)
	// CountOthers counts more reports about the same person, and more open ones about the same post.
	CountOthers(report *reportmodel.Report) (person, samePost int, err error)
	OpenAboutPost(postID uint) ([]uuid.UUID, error)
	// SetStatus closes waiting reports or opens closed ones again. It returns how many changed.
	SetStatus(ids []uuid.UUID, adminID uint, status string) (int64, error)
}
