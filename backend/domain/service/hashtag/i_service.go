package hashtagsvciface

import (
	"context"

	hashtagmodel "github.com/sunibgram/domain/model/hashtag"
)

type IHashtagService interface {
	Topics(ctx context.Context) (*hashtagmodel.Topics, error)
}
