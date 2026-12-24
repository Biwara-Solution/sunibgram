package overviewrepo

import (
	"context"

	"gorm.io/gorm"

	overviewmodel "github.com/sunibgram/domain/model/overview"
	overviewrepoiface "github.com/sunibgram/domain/repository/overview"
)

type overviewRepository struct {
	readDB *gorm.DB
}

func NewOverviewRepository(readDB *gorm.DB) overviewrepoiface.IOverviewRepository {
	return &overviewRepository{readDB: readDB}
}

func (r *overviewRepository) Get(ctx context.Context) (overviewmodel.Overview, error) {
	var out overviewmodel.Overview
	err := r.readDB.WithContext(ctx).Raw(`SELECT
		(SELECT count(*) FROM reports WHERE status = 'pending') AS open_reports,
		(SELECT count(*) FROM events WHERE status = 'pending') AS pending_events,
		(SELECT count(*) FROM feedbacks WHERE status = 'open') AS open_feedback,
		(SELECT count(*) FROM users) AS accounts,
		(SELECT count(*) FROM communities) AS communities,
		(SELECT count(*) FROM events WHERE status = 'approved' AND end_time > now()) AS upcoming_events`).Scan(&out).Error
	return out, err
}
