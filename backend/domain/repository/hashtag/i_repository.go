package hashtagrepoiface

import (
	"context"

	"github.com/google/uuid"

	hashtagmodel "github.com/sunibgram/domain/model/hashtag"
)

type IHashtagRepository interface {
	UpsertHashtags(ctx context.Context, names []string) (map[string]uuid.UUID, error)
	// SetForThread makes these the hashtags of the post. Hashtags it had before and that are not here go away.
	SetForThread(ctx context.Context, threadID uint, hashtagIDs []uuid.UUID) error
	Topics(ctx context.Context) (*hashtagmodel.Topics, error)
}
