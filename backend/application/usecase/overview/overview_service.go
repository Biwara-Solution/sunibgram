package overviewuc

import (
	"context"

	overviewmodel "github.com/sunibgram/domain/model/overview"
	overviewrepoiface "github.com/sunibgram/domain/repository/overview"
	overviewsvciface "github.com/sunibgram/domain/service/overview"
)

type OverviewService struct {
	repo overviewrepoiface.IOverviewRepository
}

func NewOverviewService(repo overviewrepoiface.IOverviewRepository) overviewsvciface.IOverviewService {
	return &OverviewService{repo: repo}
}

func (s *OverviewService) Get(ctx context.Context) (overviewmodel.Overview, error) {
	return s.repo.Get(ctx)
}
