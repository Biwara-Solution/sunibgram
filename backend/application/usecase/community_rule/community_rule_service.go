package communityruleuc

import (
	"errors"
	"strings"
	"unicode/utf8"

	communityrulemodel "github.com/sunibgram/domain/model/community_rule"
	communityrepoiface "github.com/sunibgram/domain/repository/community"
	communityrulerepoiface "github.com/sunibgram/domain/repository/community_rule"
	communityrulesvciface "github.com/sunibgram/domain/service/community_rule"
)

const (
	MaxCommunityRules      = 10
	maxCommunityRuleLength = 500
)

type CommunityRuleService struct {
	communityRepo communityrepoiface.ICommunityRepository
	ruleRepo      communityrulerepoiface.ICommunityRuleRepository
}

func NewCommunityRuleService(
	communityRepo communityrepoiface.ICommunityRepository,
	ruleRepo communityrulerepoiface.ICommunityRuleRepository,
) communityrulesvciface.ICommunityRuleService {
	return &CommunityRuleService{communityRepo: communityRepo, ruleRepo: ruleRepo}
}

func (s *CommunityRuleService) ListByCommunity(communityID uint) ([]communityrulemodel.CommunityRule, error) {
	if _, err := s.communityRepo.FindByID(communityID); err != nil {
		return nil, errors.New("community not found")
	}
	return s.ruleRepo.ListByCommunity(communityID)
}

func DedupeRuleIDs(ids []uint) []uint {
	seen := make(map[uint]struct{}, len(ids))
	out := make([]uint, 0, len(ids))
	for _, id := range ids {
		if id == 0 {
			continue
		}
		if _, ok := seen[id]; ok {
			continue
		}
		seen[id] = struct{}{}
		out = append(out, id)
	}
	return out
}

func SanitizeCommunityRules(raw []string) ([]string, error) {
	cleaned := make([]string, 0, len(raw))
	for _, r := range raw {
		t := strings.TrimSpace(r)
		if t == "" {
			continue
		}
		if utf8.RuneCountInString(t) > maxCommunityRuleLength {
			return nil, errors.New("each rule must be 500 characters or less")
		}
		cleaned = append(cleaned, t)
	}
	if len(cleaned) > MaxCommunityRules {
		return nil, errors.New("maximum 10 rules allowed")
	}
	return cleaned, nil
}
