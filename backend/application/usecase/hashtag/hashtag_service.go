package hashtaguc

import (
	"context"

	hashtagmodel "github.com/sunibgram/domain/model/hashtag"
	hashtagrepoiface "github.com/sunibgram/domain/repository/hashtag"
	hashtagsvciface "github.com/sunibgram/domain/service/hashtag"
)

type HashtagService struct {
	hashtagRepo hashtagrepoiface.IHashtagRepository
}

func NewHashtagService(hashtagRepo hashtagrepoiface.IHashtagRepository) hashtagsvciface.IHashtagService {
	return &HashtagService{hashtagRepo: hashtagRepo}
}

func (s *HashtagService) Topics(ctx context.Context) (*hashtagmodel.Topics, error) {
	return s.hashtagRepo.Topics(ctx)
}
