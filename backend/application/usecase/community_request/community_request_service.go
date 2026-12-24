package communityrequestuc

import (
	"context"
	"errors"
	"log"

	"github.com/sunibgram/application/helper"
	communitymodel "github.com/sunibgram/domain/model/community"
	communitymembermodel "github.com/sunibgram/domain/model/community_member"
	communityrequestmodel "github.com/sunibgram/domain/model/community_request"
	notificationmodel "github.com/sunibgram/domain/model/notification"
	communityrepoiface "github.com/sunibgram/domain/repository/community"
	communitymemberrepoiface "github.com/sunibgram/domain/repository/community_member"
	communityrequestrepoiface "github.com/sunibgram/domain/repository/community_request"
	userblockrepoiface "github.com/sunibgram/domain/repository/user_block"
	communityrequestsvciface "github.com/sunibgram/domain/service/community_request"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
)

type CommunityRequestService struct {
	communityRepo communityrepoiface.ICommunityRepository
	memberRepo    communitymemberrepoiface.ICommunityMemberRepository
	requestRepo   communityrequestrepoiface.ICommunityRequestRepository
	blockRepo     userblockrepoiface.IUserBlockRepository
	notification  notificationsvciface.INotificationService
}

func NewCommunityRequestService(
	communityRepo communityrepoiface.ICommunityRepository,
	memberRepo communitymemberrepoiface.ICommunityMemberRepository,
	requestRepo communityrequestrepoiface.ICommunityRequestRepository,
	blockRepo userblockrepoiface.IUserBlockRepository,
	notification notificationsvciface.INotificationService,
) communityrequestsvciface.ICommunityRequestService {
	return &CommunityRequestService{
		communityRepo: communityRepo,
		memberRepo:    memberRepo,
		requestRepo:   requestRepo,
		blockRepo:     blockRepo,
		notification:  notification,
	}
}

func (s *CommunityRequestService) Send(ctx context.Context, communityID, userID uint) error {
	community, err := s.communityRepo.FindByID(communityID)
	if err != nil {
		return errors.New("community not found")
	}
	// Cannot request to join a community owned by a blocked user (mutual hide).
	if s.blockRepo != nil && userID != community.UserID {
		blocked, err := s.blockRepo.IsBlocked(userID, community.UserID)
		if err != nil {
			return err
		}
		if blocked {
			return errors.New("blocked")
		}
	}
	if community.Visibility != communitymodel.CommunityVisibilityPrivate {
		return errors.New("community is not private, use join instead")
	}
	if _, err := s.memberRepo.FindMember(communityID, userID); err == nil {
		return errors.New("already a member")
	}
	if banned, err := s.memberRepo.IsBanned(communityID, userID); err != nil {
		return err
	} else if banned {
		return errors.New(communitymembermodel.BannedMessage)
	}
	if err := s.requestRepo.Ask(communityID, userID); err != nil {
		return err
	}
	s.tellAdmins(communityID, userID)
	return nil
}

func (s *CommunityRequestService) tellAdmins(communityID, userID uint) {
	ids, err := s.memberRepo.AdminIDs(communityID)
	if err != nil {
		log.Printf("join request without a notice: %v", err)
		return
	}
	helper.Notify(s.notification, notificationmodel.TypeCommunityRequest, userID, communityID, ids...)
}

func (s *CommunityRequestService) Cancel(ctx context.Context, communityID, userID uint) error {
	return s.requestRepo.Cancel(communityID, userID)
}

func (s *CommunityRequestService) Approve(ctx context.Context, communityID, adminUserID, targetUserID uint) error {
	if err := s.requireAdmin(communityID, adminUserID); err != nil {
		return err
	}
	pending, err := s.requestRepo.IsPending(communityID, targetUserID)
	if err != nil {
		return err
	}
	if !pending {
		return errors.New("request not found")
	}
	if err := s.memberRepo.Save(&communitymembermodel.CommunityMember{
		CommunityID: communityID,
		UserID:      targetUserID,
		Role:        communitymembermodel.CommunityMemberRoleMember,
	}); err != nil {
		return err
	}
	helper.Notify(s.notification, notificationmodel.TypeCommunityAccepted, adminUserID, communityID, targetUserID)
	return nil
}

func (s *CommunityRequestService) Decline(ctx context.Context, communityID, adminUserID, targetUserID uint) error {
	if err := s.requireAdmin(communityID, adminUserID); err != nil {
		return err
	}
	return s.requestRepo.Decline(communityID, targetUserID)
}

func (s *CommunityRequestService) GetPending(ctx context.Context, communityID, adminUserID uint) ([]communityrequestmodel.PendingRequest, error) {
	if err := s.requireAdmin(communityID, adminUserID); err != nil {
		return nil, err
	}
	return s.requestRepo.FindPending(ctx, communityID)
}

func (s *CommunityRequestService) requireAdmin(communityID, userID uint) error {
	member, err := s.memberRepo.FindMember(communityID, userID)
	if err != nil || !member.IsAdmin() {
		return errors.New("forbidden")
	}
	return nil
}
