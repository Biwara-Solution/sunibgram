package likerepo

import (
	"context"

	"gorm.io/gorm"

	likemodel "github.com/sunibgram/domain/model/like"
	threadmodel "github.com/sunibgram/domain/model/thread"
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
	if err := r.base.SaveRecord(like); err != nil {
		return err
	}
	r.base.WriteDB.Model(&threadmodel.Thread{}).Where("thread_id = ?", like.ThreadID).
		UpdateColumn("like_count", gorm.Expr("like_count + 1"))
	infrarepoShared.PatchEventCounterByThreadID(r.base.WriteDB, r.base.Cache, like.ThreadID, "like_count", 1)
	hashtagrepo.PatchHashtagCounterByThreadID(r.base.WriteDB, r.base.Cache, like.ThreadID, "like_count", 1)
	infrarepoShared.ForgetPosts(context.Background(), r.base.Cache, like.ThreadID)
	return nil
}

func (r *LikeRepository) Delete(userID, threadID uint) error {
	if err := r.base.DeleteRecord(userID, threadID, &likemodel.Like{}); err != nil {
		return err
	}
	r.base.WriteDB.Model(&threadmodel.Thread{}).Where("thread_id = ?", threadID).
		UpdateColumn("like_count", gorm.Expr("GREATEST(like_count - 1, 0)"))
	infrarepoShared.PatchEventCounterByThreadID(r.base.WriteDB, r.base.Cache, threadID, "like_count", -1)
	hashtagrepo.PatchHashtagCounterByThreadID(r.base.WriteDB, r.base.Cache, threadID, "like_count", -1)
	infrarepoShared.ForgetPosts(context.Background(), r.base.Cache, threadID)
	return nil
}

func (r *LikeRepository) Exists(userID, threadID uint) (bool, error) {
	return r.base.Exists(userID, threadID, &likemodel.Like{})
}
