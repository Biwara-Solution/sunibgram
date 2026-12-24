package insightuc

import (
	"context"
	"errors"
	"slices"

	insightmodel "github.com/sunibgram/domain/model/insight"
	insightrepoiface "github.com/sunibgram/domain/repository/insight"
	threadrepoiface "github.com/sunibgram/domain/repository/thread"
	insightsvciface "github.com/sunibgram/domain/service/insight"
)

type InsightService struct {
	insights insightrepoiface.IInsightRepository
	threads  threadrepoiface.IThreadRepository
}

func NewInsightService(insights insightrepoiface.IInsightRepository, threads threadrepoiface.IThreadRepository) insightsvciface.IInsightService {
	return &InsightService{insights: insights, threads: threads}
}

func (s *InsightService) Summary(ctx context.Context, userID uint, days int) (*insightmodel.Summary, error) {
	if !slices.Contains(insightmodel.Periods, days) {
		return nil, errors.New("invalid number of days")
	}
	return s.insights.Summary(ctx, userID, days)
}

func (s *InsightService) Post(ctx context.Context, userID, threadID uint) (*insightmodel.Post, error) {
	post, err := s.threads.FindByID(threadID)
	if err != nil {
		return nil, errors.New("thread not found")
	}
	if post.UserID != userID {
		return nil, errors.New("forbidden")
	}
	return s.insights.Post(ctx, threadID)
}
