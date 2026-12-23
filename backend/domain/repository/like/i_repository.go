package likerepoiface

import (
	likemodel "github.com/sunibgram/domain/model/like"
)

type ILikeRepository interface {
	Save(like *likemodel.Like) error
	Delete(userID, threadID uint) error
	Exists(userID, threadID uint) (bool, error)
}
