package insightsvciface

import (
	"context"

	insightmodel "github.com/sunibgram/domain/model/insight"
)

type IInsightService interface {
	Summary(ctx context.Context, userID uint, days int) (*insightmodel.Summary, error)
	// Post answers only the author of the post.
	Post(ctx context.Context, userID, threadID uint) (*insightmodel.Post, error)
}
