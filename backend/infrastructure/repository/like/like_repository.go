package likerepo

import (
	"context"

	"gorm.io/gorm"

	likemodel "github.com/sunibgram/domain/model/like"
	likerepoiface "github.com/sunibgram/domain/repository/like"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
	hashtagrepo "github.com/sunibgram/infrastructure/repository/hashtag"
)

type LikeRepository struct {
	base *infrarepoShared.InteractionRepo
}

func NewLikeRepository(writeDB, readDB *gorm.DB, c *cache.Cache) likerepoiface.ILikeRepository {
	return &LikeRepository{
		base: infrarepoShared.NewInteractionRepo(writeDB, readDB, c, "likes"),
	}
}

func (r *LikeRepository) Save(like *likemodel.Like) error {
	added, err := r.base.Add(like, like.ThreadID, "like_count")
	if err != nil || !added {
		return err
	}
	infrarepoShared.PatchEventCounterByThreadID(r.base.WriteDB, r.base.Cache, like.ThreadID, "like_count", 1)
	hashtagrepo.PatchHashtagCounterByThreadID(r.base.WriteDB, r.base.Cache, like.ThreadID, "like_count", 1)
	infrarepoShared.ForgetPosts(context.Background(), r.base.Cache, like.ThreadID)
	return nil
}

func (r *LikeRepository) Delete(userID, threadID uint) error {
	removed, err := r.base.Remove(userID, threadID, &likemodel.Like{}, "like_count")
	if err != nil || !removed {
		return err
	}
	infrarepoShared.PatchEventCounterByThreadID(r.base.WriteDB, r.base.Cache, threadID, "like_count", -1)
	hashtagrepo.PatchHashtagCounterByThreadID(r.base.WriteDB, r.base.Cache, threadID, "like_count", -1)
	infrarepoShared.ForgetPosts(context.Background(), r.base.Cache, threadID)
	return nil
}

func (r *LikeRepository) Exists(userID, threadID uint) (bool, error) {
	return r.base.Exists(userID, threadID, &likemodel.Like{})
}
