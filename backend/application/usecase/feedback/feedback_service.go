package feedbackuc

import (
	"strings"

	"github.com/google/uuid"

	"github.com/sunibgram/application/helper"
	feedbackmodel "github.com/sunibgram/domain/model/feedback"
	feedbackrepoiface "github.com/sunibgram/domain/repository/feedback"
	feedbacksvciface "github.com/sunibgram/domain/service/feedback"
)

type FeedbackService struct {
	repo feedbackrepoiface.IFeedbackRepository
}

func NewFeedbackService(repo feedbackrepoiface.IFeedbackRepository) feedbacksvciface.IFeedbackService {
	return &FeedbackService{repo: repo}
}

func (s *FeedbackService) Create(userID uint, fType, body string) (uuid.UUID, error) {
	if err := feedbackmodel.ValidateType(fType); err != nil {
		return uuid.Nil, err
	}
	cleanBody, err := feedbackmodel.ValidateBody(body)
	if err != nil {
		return uuid.Nil, err
	}
	f := &feedbackmodel.Feedback{UserID: userID, Type: fType, Body: cleanBody, Status: feedbackmodel.StatusOpen}
	if err := s.repo.Save(f); err != nil {
		return uuid.Nil, err
	}
	return f.ID, nil
}

func (s *FeedbackService) List(fType, status, query string, page, limit int) ([]feedbackmodel.Feedback, int64, error) {
	if fType != "" {
		if err := feedbackmodel.ValidateType(fType); err != nil {
			return nil, 0, err
		}
	}
	if status != "" {
		if err := feedbackmodel.ValidateStatus(status); err != nil {
			return nil, 0, err
		}
	}
	page, limit = helper.NormalizePageLimit(page, limit, 20)
	return s.repo.FindAll(feedbackrepoiface.ListFilter{Type: fType, Status: status, Query: strings.TrimSpace(query), Page: page, Limit: limit})
}

func (s *FeedbackService) UpdateStatus(id uuid.UUID, status string) error {
	if err := feedbackmodel.ValidateStatus(status); err != nil {
		return err
	}
	return s.repo.UpdateStatus(id, status)
}

func (s *FeedbackService) Delete(id uuid.UUID) error {
	return s.repo.Delete(id)
}
