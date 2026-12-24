package reportuc

import (
	"context"
	"errors"
	"strings"
	"unicode/utf8"

	"github.com/google/uuid"

	"github.com/sunibgram/application/helper"
	reportmodel "github.com/sunibgram/domain/model/report"
	reportrepoiface "github.com/sunibgram/domain/repository/report"
	threadrepoiface "github.com/sunibgram/domain/repository/thread"
	userrepoiface "github.com/sunibgram/domain/repository/user"
	violationrepoiface "github.com/sunibgram/domain/repository/violation"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
	reportsvciface "github.com/sunibgram/domain/service/report"
)

type ReportService struct {
	reportRepo    reportrepoiface.IReportRepository
	violationRepo violationrepoiface.IViolationRepository
	userRepo      userrepoiface.IUserRepository
	threadRepo    threadrepoiface.IThreadRepository
	notification  notificationsvciface.INotificationService
}

func NewReportService(
	reportRepo reportrepoiface.IReportRepository,
	violationRepo violationrepoiface.IViolationRepository,
	userRepo userrepoiface.IUserRepository,
	threadRepo threadrepoiface.IThreadRepository,
	notification notificationsvciface.INotificationService,
) reportsvciface.IReportService {
	return &ReportService{reportRepo: reportRepo, violationRepo: violationRepo, userRepo: userRepo, threadRepo: threadRepo, notification: notification}
}

func (s *ReportService) Create(reporterID uint, reportedUserID, reportedPostID *uint, violationID uuid.UUID, explanation string) error {
	explanation = strings.TrimSpace(explanation)
	if utf8.RuneCountInString(explanation) > 2000 {
		return errors.New("explanation must be 2000 characters or less")
	}
	if (reportedUserID == nil) == (reportedPostID == nil) {
		return errors.New("exactly one reported_user_id or reported_post_id is required")
	}
	if _, err := s.violationRepo.FindByID(violationID); err != nil {
		return errors.New("violation not found")
	}
	report := &reportmodel.Report{
		ReporterID:     reporterID,
		About:          reportmodel.AboutPerson,
		ReportedUserID: reportedUserID,
		ReportedPostID: reportedPostID,
		ViolationID:    violationID,
		Explanation:    explanation,
		Status:         reportmodel.ReportStatusPending,
	}
	if reportedPostID != nil {
		post, err := s.threadRepo.FindByID(*reportedPostID)
		if err != nil {
			return errors.New("reported post not found")
		}
		report.About, report.PostText, report.ReportedUserID = reportmodel.AboutPost, post.Content, &post.UserID
		if post.ParentID != nil {
			report.About = reportmodel.AboutReply
		}
	} else {
		if *reportedUserID == reporterID {
			return errors.New("you cannot report yourself")
		}
		if _, err := s.userRepo.FindByID(*reportedUserID); err != nil {
			return errors.New("reported user not found")
		}
	}
	// A second report about the same thing tells the admins nothing new.
	if open, err := s.reportRepo.IsOpen(report); err != nil || open {
		return err
	}
	return s.reportRepo.Save(report)
}

func (s *ReportService) List(status, query string, page, limit int) ([]reportmodel.Item, int64, error) {
	if status != "" && !reportmodel.IsValidStatus(status) {
		return nil, 0, errors.New("invalid report status")
	}
	page, limit = helper.NormalizePageLimit(page, limit, 20)
	return s.reportRepo.List(status, strings.TrimSpace(query), page, limit)
}

func (s *ReportService) Get(id uuid.UUID) (*reportmodel.Detail, error) {
	item, err := s.reportRepo.FindItem(id)
	if err != nil {
		return nil, err
	}
	detail := &reportmodel.Detail{Item: *item}
	if detail.OtherReports, detail.SamePost, err = s.reportRepo.CountOthers(&item.Report); err != nil {
		return nil, err
	}
	if item.ReportedPostID == nil {
		return detail, nil
	}
	if detail.Post, err = s.threadRepo.FindByID(*item.ReportedPostID); err != nil {
		detail.Post = nil // deleted a moment ago
		return detail, nil
	}
	if detail.Post.ParentID != nil {
		if parent, err := s.threadRepo.FindByID(*detail.Post.ParentID); err == nil {
			detail.Parent = parent
		}
	}
	return detail, nil
}

func (s *ReportService) SetStatus(id uuid.UUID, adminID uint, status string) error {
	if !reportmodel.IsValidStatus(status) {
		return errors.New("invalid report status")
	}
	return s.close([]uuid.UUID{id}, adminID, status)
}

func (s *ReportService) close(ids []uuid.UUID, adminID uint, status string) error {
	changed, err := s.reportRepo.SetStatus(ids, adminID, status)
	if err == nil && changed == 0 {
		return errors.New("report was already answered")
	}
	return err
}

func (s *ReportService) RemovePost(ctx context.Context, id uuid.UUID, adminID uint) error {
	report, err := s.reportRepo.FindItem(id)
	if err != nil {
		return err
	}
	if report.Status != reportmodel.ReportStatusPending {
		return errors.New("report was already answered")
	}
	if report.ReportedPostID == nil {
		return errors.New("thread not found")
	}
	// Read before the post goes, because the reports lose their link to it.
	ids, err := s.reportRepo.OpenAboutPost(*report.ReportedPostID)
	if err != nil {
		return err
	}
	if err := s.threadRepo.Delete(*report.ReportedPostID); err != nil {
		return err
	}
	if err := s.close(append(ids, id), adminID, reportmodel.ReportStatusResolved); err != nil {
		return err
	}
	helper.NotifyPostRemoved(s.notification, id.String())
	return nil
}
