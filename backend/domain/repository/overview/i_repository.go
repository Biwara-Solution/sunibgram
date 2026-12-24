package overviewrepoiface

import (
	"context"

	overviewmodel "github.com/sunibgram/domain/model/overview"
)

type IOverviewRepository interface {
	Get(ctx context.Context) (overviewmodel.Overview, error)
}
