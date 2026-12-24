package communityuc

import (
	"context"
	"errors"
	"strings"
	"unicode/utf8"

	communitymodel "github.com/sunibgram/domain/model/community"
	communitymembermodel "github.com/sunibgram/domain/model/community_member"
	communityrepoiface "github.com/sunibgram/domain/repository/community"
	communitymemberrepoiface "github.com/sunibgram/domain/repository/community_member"
	communitymembersvciface "github.com/sunibgram/domain/service/community_member"
)

type CommunityMemberService struct {
	communityRepo communityrepoiface.ICommunityRepository
	memberRepo    communitymemberrepoiface.ICommunityMemberRepository
}

func NewCommunityMemberService(
	communityRepo communityrepoiface.ICommunityRepository,
	memberRepo communitymemberrepoiface.ICommunityMemberRepository,
) communitymembersvciface.ICommunityMemberService {
	return &CommunityMemberService{communityRepo: communityRepo, memberRepo: memberRepo}
}

func (s *CommunityMemberService) Join(ctx context.Context, communityID, userID uint) error {
	community, err := s.communityRepo.FindByID(communityID)
	if err != nil {
		return errors.New("community not found")
	}
	if _, err := s.memberRepo.FindMember(communityID, userID); err == nil {
		return errors.New("already a member")
	}
	if community.Visibility == communitymodel.CommunityVisibilityPrivate {
		return errors.New("community is private, send a join request instead")
	}
	return s.memberRepo.Save(&communitymembermodel.CommunityMember{
		CommunityID: communityID,
		UserID:      userID,
		Role:        communitymembermodel.CommunityMemberRoleMember,
	})
}

func (s *CommunityMemberService) Leave(ctx context.Context, communityID, userID uint) error {
	if _, err := s.communityRepo.FindByID(communityID); err != nil {
		return errors.New("community not found")
	}
	return s.memberRepo.Delete(communityID, userID)
}

func (s *CommunityMemberService) GetPeople(ctx context.Context, communityID, viewerID uint, role communitymembermodel.CommunityMemberRole, query string, page, limit int) ([]communitymembermodel.Person, error) {
	community, err := s.communityRepo.FindByID(communityID)
	if err != nil {
		return nil, errors.New("community not found")
	}
	viewer, err := s.memberRepo.FindMember(communityID, viewerID)
	if err != nil {
		if community.Visibility == communitymodel.CommunityVisibilityPrivate && role != communitymembermodel.CommunityMemberRoleAdmin {
			return nil, errors.New("forbidden")
		}
		viewer = &communitymembermodel.CommunityMember{UserID: viewerID}
	}
	// An admin has to be able to remove someone even when one of them blocked the other.
	people, err := s.memberRepo.FindPeople(ctx, communityID, viewerID, role, strings.TrimSpace(query), viewer.IsAdmin(), page, limit)
	if err != nil {
		return nil, err
	}
	for i := range people {
		people[i].CanManage = viewer.CanManage(people[i].UserID, people[i].Role, people[i].AdminSince)
	}
	return people, nil
}

func (s *CommunityMemberService) RemoveMember(ctx context.Context, communityID, actorUserID, targetUserID uint) error {
	if err := s.checkCanManage(communityID, actorUserID, targetUserID); err != nil {
		return err
	}
	return s.memberRepo.Delete(communityID, targetUserID)
}

func (s *CommunityMemberService) UpdateRole(ctx context.Context, communityID, actorUserID, targetUserID uint, role communitymembermodel.CommunityMemberRole) error {
	if role != communitymembermodel.CommunityMemberRoleMember && role != communitymembermodel.CommunityMemberRoleAdmin {
		return errors.New("invalid role")
	}
	if actorUserID == targetUserID {
		// Everyone may step down. Nobody makes themselves an admin.
		if member, err := s.memberRepo.FindMember(communityID, actorUserID); err != nil || !member.IsAdmin() {
			return errors.New("forbidden")
		}
		return s.memberRepo.UpdateRole(communityID, targetUserID, role)
	}
	if err := s.checkCanManage(communityID, actorUserID, targetUserID); err != nil {
		return err
	}
	return s.memberRepo.UpdateRole(communityID, targetUserID, role)
}

func (s *CommunityMemberService) Ban(ctx context.Context, communityID, actorUserID, targetUserID uint, reason string) error {
	if err := s.requireAdmin(communityID, actorUserID); err != nil {
		return err
	}
	reason = strings.TrimSpace(reason)
	if utf8.RuneCountInString(reason) > communitymembermodel.MaxBanReason {
		return errors.New("reason is too long")
	}
	return s.memberRepo.Ban(communityID, targetUserID, actorUserID, reason)
}

func (s *CommunityMemberService) LiftBan(ctx context.Context, communityID, actorUserID, targetUserID uint) error {
	if err := s.requireAdmin(communityID, actorUserID); err != nil {
		return err
	}
	return s.memberRepo.LiftBan(communityID, targetUserID)
}

func (s *CommunityMemberService) GetBanned(ctx context.Context, communityID, actorUserID uint, page, limit int) ([]communitymembermodel.BannedPerson, error) {
	if err := s.requireAdmin(communityID, actorUserID); err != nil {
		return nil, err
	}
	return s.memberRepo.FindBanned(ctx, communityID, page, limit)
}

func (s *CommunityMemberService) requireAdmin(communityID, userID uint) error {
	if member, err := s.memberRepo.FindMember(communityID, userID); err != nil || !member.IsAdmin() {
		return errors.New("forbidden")
	}
	return nil
}

// checkCanManage stops anyone who may not change the membership of the target.
func (s *CommunityMemberService) checkCanManage(communityID, actorUserID, targetUserID uint) error {
	actor, err := s.memberRepo.FindMember(communityID, actorUserID)
	if err != nil || !actor.IsAdmin() {
		return errors.New("forbidden")
	}
	target, err := s.memberRepo.FindMember(communityID, targetUserID)
	if err != nil {
		return errors.New("member not found")
	}
	if !actor.CanManage(target.UserID, target.Role, target.AdminSince) {
		return errors.New("forbidden")
	}
	return nil
}
