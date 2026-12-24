package reportrepo

import (
	"errors"
	"strings"

	"github.com/google/uuid"
	"gorm.io/gorm"
	"gorm.io/gorm/clause"

	reportmodel "github.com/sunibgram/domain/model/report"
	reportrepoiface "github.com/sunibgram/domain/repository/report"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

type reportRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
}

func NewReportRepository(writeDB, readDB *gorm.DB) reportrepoiface.IReportRepository {
	return &reportRepository{writeDB: writeDB, readDB: readDB}
}

func (r *reportRepository) Save(report *reportmodel.Report) error {
	// Two taps at the same moment make one report.
	return r.writeDB.Clauses(clause.OnConflict{DoNothing: true}).Create(report).Error
}

func (r *reportRepository) IsOpen(report *reportmodel.Report) (bool, error) {
	q := r.writeDB.Model(&reportmodel.Report{}).Where("reporter_id = ? AND status = ?", report.ReporterID, reportmodel.ReportStatusPending)
	if report.ReportedPostID != nil {
		q = q.Where("reported_post_id = ?", *report.ReportedPostID)
	} else {
		q = q.Where("about = ? AND reported_user_id = ?", reportmodel.AboutPerson, report.ReportedUserID)
	}
	var n int64
	err := q.Count(&n).Error
	return n > 0, err
}

func items(db *gorm.DB) *gorm.DB {
	return db.Table("reports").
		Joins("JOIN violations ON violations.id = reports.violation_id").
		Joins("LEFT JOIN users reporter ON reporter.user_id = reports.reporter_id").
		Joins("LEFT JOIN users person ON person.user_id = reports.reported_user_id").
		Joins("LEFT JOIN users closer ON closer.user_id = reports.closed_by")
}

const itemColumns = `reports.*, violations.name AS violation_name, COALESCE(reporter.user_name, '') AS reporter_name,
	person.user_name AS person_name, closer.user_name AS closed_by_name,
	(SELECT p.avatar_object_name FROM user_profiles p WHERE p.user_id = reports.reported_user_id) AS person_avatar,
	EXISTS (SELECT 1 FROM thread_media m WHERE m.thread_id = reports.reported_post_id) AS has_media`

func (r *reportRepository) List(status, query string, page, limit int) ([]reportmodel.Item, int64, error) {
	q := items(r.readDB)
	if status != "" {
		q = q.Where("reports.status = ?", status)
	}
	if query != "" {
		like := infrarepoShared.LikePattern(query)
		q = q.Where("reports.post_text ILIKE ? OR person.user_name ILIKE ? OR reporter.user_name ILIKE ? OR violations.name ILIKE ?", like, like, like, like)
	}
	q = q.Session(&gorm.Session{})
	var total int64
	if err := q.Count(&total).Error; err != nil {
		return nil, 0, err
	}
	var found []reportmodel.Item
	err := q.Select(itemColumns).
		Order("reports.status <> 'pending', CASE WHEN reports.status = 'pending' THEN reports.created_at END, reports.created_at DESC, reports.id").
		Offset((page - 1) * limit).Limit(limit).Scan(&found).Error
	return found, total, err
}

func (r *reportRepository) FindItem(id uuid.UUID) (*reportmodel.Item, error) {
	var found []reportmodel.Item
	if err := items(r.readDB).Select(itemColumns).Where("reports.id = ?", id).Limit(1).Scan(&found).Error; err != nil {
		return nil, err
	}
	if len(found) == 0 {
		return nil, errors.New("report not found")
	}
	return &found[0], nil
}

func (r *reportRepository) CountOthers(report *reportmodel.Report) (person, samePost int, err error) {
	var counts struct{ Person, SamePost int }
	err = r.readDB.Raw(`SELECT count(*) AS person,
			count(*) FILTER (WHERE status = 'pending' AND reported_post_id = ?) AS same_post
		FROM reports WHERE reported_user_id = ? AND id <> ?`,
		report.ReportedPostID, report.ReportedUserID, report.ID).Scan(&counts).Error
	return counts.Person, counts.SamePost, err
}

func (r *reportRepository) OpenAboutPost(postID uint) ([]uuid.UUID, error) {
	var ids []uuid.UUID
	err := r.writeDB.Table("reports").Where("reported_post_id = ? AND status = 'pending'", postID).Pluck("id", &ids).Error
	return ids, err
}

func (r *reportRepository) SetStatus(ids []uuid.UUID, adminID uint, status string) (int64, error) {
	q := r.writeDB.Table("reports").Where("id IN ?", ids)
	changes := map[string]any{"status": status, "closed_by": adminID, "closed_at": gorm.Expr("now()"), "updated_at": gorm.Expr("now()")}
	if status == reportmodel.ReportStatusPending {
		q = q.Where("status <> 'pending'")
		changes["closed_by"], changes["closed_at"] = nil, nil
	} else {
		q = q.Where("status = 'pending'")
	}
	result := q.Updates(changes)
	if result.Error != nil && strings.Contains(result.Error.Error(), "SQLSTATE 23505") {
		return 0, errors.New("this person already has an open report about the same thing")
	}
	return result.RowsAffected, result.Error
}
