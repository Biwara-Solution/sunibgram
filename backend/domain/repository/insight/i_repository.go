package insightrepoiface

import (
	"context"

	insightmodel "github.com/sunibgram/domain/model/insight"
)

type IInsightRepository interface {
	Summary(ctx context.Context, userID uint, days int) (*insightmodel.Summary, error)
	Post(ctx context.Context, threadID uint) (*insightmodel.Post, error)
}
