package likesvciface

import (
	"context"

	threadmodel "github.com/sunibgram/domain/model/thread"
)

type ILikeService interface {
	Like(userID, threadID uint) error
	Unlike(userID, threadID uint) error
	GetMyLikes(ctx context.Context, userID uint, cursor string, limit int) (*threadmodel.Page, error)
}
