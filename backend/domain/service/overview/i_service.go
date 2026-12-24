package overviewsvciface

import (
	"context"

	overviewmodel "github.com/sunibgram/domain/model/overview"
)

type IOverviewService interface {
	Get(ctx context.Context) (overviewmodel.Overview, error)
}
