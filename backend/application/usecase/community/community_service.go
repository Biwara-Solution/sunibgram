package communityuc

import (
	"context"
	"errors"
	"log"
	"mime/multipart"
	"strings"
	"unicode/utf8"

	"github.com/google/uuid"
	"gorm.io/gorm"

	"github.com/sunibgram/application/helper"
	communityruleuc "github.com/sunibgram/application/usecase/community_rule"
	storageuc "github.com/sunibgram/application/usecase/storage"
	communitymodel "github.com/sunibgram/domain/model/community"
	communitymembermodel "github.com/sunibgram/domain/model/community_member"
	communityrulemodel "github.com/sunibgram/domain/model/community_rule"
	categoryrepoiface "github.com/sunibgram/domain/repository/category"
	communityrepoiface "github.com/sunibgram/domain/repository/community"
	communitymemberrepoiface "github.com/sunibgram/domain/repository/community_member"
	communityrequestrepoiface "github.com/sunibgram/domain/repository/community_request"
	communityrulerepoiface "github.com/sunibgram/domain/repository/community_rule"
	userrepoiface "github.com/sunibgram/domain/repository/user"
	communitysvciface "github.com/sunibgram/domain/service/community"
	communityactionconfirmationsvciface "github.com/sunibgram/domain/service/community_action_confirmation"
)

type CommunityService struct {
	communityRepo  communityrepoiface.ICommunityRepository
	memberRepo     communitymemberrepoiface.ICommunityMemberRepository
	requestRepo    communityrequestrepoiface.ICommunityRequestRepository
	userRepo       userrepoiface.IUserRepository
	categoryRepo   categoryrepoiface.ICategoryRepository
	ruleRepo       communityrulerepoiface.ICommunityRuleRepository
	storageUsecase *storageuc.StorageUsecase
	auditSvc       communityactionconfirmationsvciface.ICommunityActionConfirmationService
}

func NewCommunityService(
	communityRepo communityrepoiface.ICommunityRepository,
	memberRepo communitymemberrepoiface.ICommunityMemberRepository,
	requestRepo communityrequestrepoiface.ICommunityRequestRepository,
	userRepo userrepoiface.IUserRepository,
	categoryRepo categoryrepoiface.ICategoryRepository,
	ruleRepo communityrulerepoiface.ICommunityRuleRepository,
	storageUsecase *storageuc.StorageUsecase,
	auditSvc communityactionconfirmationsvciface.ICommunityActionConfirmationService,
) communitysvciface.ICommunityService {
	return &CommunityService{
		communityRepo:  communityRepo,
		memberRepo:     memberRepo,
		requestRepo:    requestRepo,
		userRepo:       userRepo,
		categoryRepo:   categoryRepo,
		ruleRepo:       ruleRepo,
		storageUsecase: storageUsecase,
		auditSvc:       auditSvc,
	}
}

func (s *CommunityService) Create(ctx context.Context, userID uint, name, description string, rules []string, categoryID *uuid.UUID, visibility communitymodel.CommunityVisibility, banner *multipart.FileHeader) (*communitymodel.Community, []communityrulemodel.CommunityRule, error) {
	if _, err := s.userRepo.FindByID(userID); err != nil {
		return nil, nil, errors.New("user not found")
	}
	name = strings.TrimSpace(name)
	if name == "" {
		return nil, nil, errors.New("name is required")
	}
	if utf8.RuneCountInString(name) > 50 {
		return nil, nil, errors.New("name must be 50 characters or less")
	}
	description = strings.TrimSpace(description)
	if utf8.RuneCountInString(description) > 2000 {
		return nil, nil, errors.New("description must be 2000 characters or less")
	}
	if err := s.ensureCommunityNameAvailable(name, nil); err != nil {
		return nil, nil, err
	}
	if visibility != communitymodel.CommunityVisibilityPublic && visibility != communitymodel.CommunityVisibilityPrivate {
		visibility = communitymodel.CommunityVisibilityPublic
	}
	if err := s.validateCategoryID(categoryID); err != nil {
		return nil, nil, err
	}
	cleanedRules, err := communityruleuc.SanitizeCommunityRules(rules)
	if err != nil {
		return nil, nil, err
	}

	community := &communitymodel.Community{
		UserID:      userID,
		Name:        name,
		Description: description,
		CategoryID:  categoryID,
		Visibility:  visibility,
		MemberCount: 1,
	}

	if banner != nil {
		objName, err := s.uploadImage(ctx, banner, "community_banner")
		if err != nil {
			return nil, nil, err
		}
		community.BannerObjectName = objName
	}

	var savedRules []communityrulemodel.CommunityRule
	if err := s.communityRepo.Transaction(func(tx *gorm.DB) error {
		if err := s.communityRepo.SaveWithTx(tx, community); err != nil {
			return err
		}

		member := &communitymembermodel.CommunityMember{
			CommunityID: community.CommunityID,
			UserID:      userID,
			Role:        communitymembermodel.CommunityMemberRoleAdmin,
		}
		if err := s.memberRepo.SaveWithTx(tx, member); err != nil {
			return err
		}

		savedRules = communityruleuc.BuildCommunityRules(community.CommunityID, cleanedRules)
		return s.ruleRepo.BulkCreateWithTx(tx, savedRules)
	}); err != nil {
		if community.BannerObjectName != "" {
			_ = s.storageUsecase.Delete(ctx, community.BannerObjectName)
		}
		return nil, nil, err
	}

	s.hydrateCommunityCategory(community)
	return community, savedRules, nil
}

func (s *CommunityService) Update(ctx context.Context, id, userID uint, name, description string, keepRuleIDs []uint, newRules []string, categoryID *uuid.UUID, visibility communitymodel.CommunityVisibility, banner *multipart.FileHeader, clearBanner, confirmPublic bool) (*communitymodel.Community, []communityrulemodel.CommunityRule, error) {
	community, err := s.communityRepo.FindByID(id)
	if err != nil {
		return nil, nil, errors.New("community not found")
	}
	actor, err := s.memberRepo.FindMember(id, userID)
	if err != nil || !actor.IsAdmin() {
		return nil, nil, errors.New("forbidden")
	}
	name = strings.TrimSpace(name)
	if name == "" {
		return nil, nil, errors.New("name is required")
	}
	if utf8.RuneCountInString(name) > 50 {
		return nil, nil, errors.New("name must be 50 characters or less")
	}
	description = strings.TrimSpace(description)
	if utf8.RuneCountInString(description) > 2000 {
		return nil, nil, errors.New("description must be 2000 characters or less")
	}
	if err := s.ensureCommunityNameAvailable(name, &id); err != nil {
		return nil, nil, err
	}
	if visibility != communitymodel.CommunityVisibilityPublic && visibility != communitymodel.CommunityVisibilityPrivate {
		visibility = communitymodel.CommunityVisibilityPublic
	}
	if err := s.validateCategoryID(categoryID); err != nil {
		return nil, nil, err
	}
	dedupedKeepIDs := communityruleuc.DedupeRuleIDs(keepRuleIDs)
	cleanedNewRules, err := communityruleuc.SanitizeCommunityRules(newRules)
	if err != nil {
		return nil, nil, err
	}
	if len(dedupedKeepIDs)+len(cleanedNewRules) > communityruleuc.MaxCommunityRules {
		return nil, nil, errors.New("maximum 10 rules allowed")
	}
	if len(dedupedKeepIDs) > 0 {
		existing, err := s.ruleRepo.ListByIDsAndCommunity(community.CommunityID, dedupedKeepIDs)
		if err != nil {
			return nil, nil, err
		}
		if len(existing) != len(dedupedKeepIDs) {
			return nil, nil, errors.New("one or more keep_rule_ids do not belong to community")
		}
	}

	if community.Visibility == communitymodel.CommunityVisibilityPrivate && visibility == communitymodel.CommunityVisibilityPublic && !confirmPublic {
		return nil, nil, errors.New("confirm that everybody can read the old posts too")
	}
	community.Name = name
	community.Description = description
	community.CategoryID = categoryID
	community.Visibility = visibility

	if clearBanner {
		community.BannerObjectName = ""
	} else if banner != nil {
		if community.BannerObjectName, err = s.uploadImage(ctx, banner, "community_banner"); err != nil {
			return nil, nil, err
		}
	}

	var savedRules []communityrulemodel.CommunityRule
	if err := s.communityRepo.Transaction(func(tx *gorm.DB) error {
		if err := s.communityRepo.UpdateWithTx(tx, community); err != nil {
			return err
		}
		if err := s.ruleRepo.DeleteByCommunityNotInWithTx(tx, community.CommunityID, dedupedKeepIDs); err != nil {
			return err
		}
		// Two-phase reorder: shift kept rules to negative temp order to avoid unique idx conflict.
		for i, ruleID := range dedupedKeepIDs {
			if err := s.ruleRepo.UpdateOrderWithTx(tx, ruleID, -(i + 1)); err != nil {
				return err
			}
		}
		for i, ruleID := range dedupedKeepIDs {
			if err := s.ruleRepo.UpdateOrderWithTx(tx, ruleID, i+1); err != nil {
				return err
			}
		}
		newRuleRecords := make([]communityrulemodel.CommunityRule, len(cleanedNewRules))
		for i, text := range cleanedNewRules {
			newRuleRecords[i] = communityrulemodel.CommunityRule{
				CommunityID: community.CommunityID,
				OrderNum:    len(dedupedKeepIDs) + i + 1,
				Text:        text,
			}
		}
		return s.ruleRepo.BulkCreateWithTx(tx, newRuleRecords)
	}); err != nil {
		return nil, nil, err
	}
	s.communityRepo.Forget(community.CommunityID)
	final, err := s.ruleRepo.ListByCommunity(community.CommunityID)
	if err != nil {
		return nil, nil, err
	}
	savedRules = final

	s.hydrateCommunityCategory(community)
	return community, savedRules, nil
}

func (s *CommunityService) Delete(ctx context.Context, id, userID uint) error {
	community, err := s.communityRepo.FindByID(id)
	if err != nil {
		return errors.New("community not found")
	}
	actor, err := s.memberRepo.FindMember(id, userID)
	if err != nil || !actor.IsAdmin() {
		return errors.New("forbidden")
	}
	if err := s.communityRepo.Delete(id); err != nil {
		return err
	}
	if s.auditSvc != nil {
		if err := s.auditSvc.RecordCommunityDeletion(ctx, id, userID, community.Name); err != nil {
			log.Printf("community %d deleted by %d, but not recorded: %v", id, userID, err)
		}
	}
	return nil
}

func (s *CommunityService) GetByID(id uint) (*communitymodel.Community, error) {
	community, err := s.communityRepo.FindByID(id)
	if err != nil {
		return nil, err
	}
	s.hydrateCommunityCategory(community)
	return community, nil
}

func (s *CommunityService) GetMembership(communityID, userID uint) (role communitymembermodel.CommunityMemberRole, requested, banned bool, err error) {
	member, err := s.memberRepo.FindMember(communityID, userID)
	if err == nil {
		return member.Role, false, false, nil
	}
	if !errors.Is(err, gorm.ErrRecordNotFound) {
		return "", false, false, err
	}
	if banned, err = s.memberRepo.IsBanned(communityID, userID); err != nil || banned {
		return "", false, banned, err
	}
	requested, err = s.requestRepo.IsPending(communityID, userID)
	return "", requested, false, err
}

func (s *CommunityService) GetURL(objectName string) string {
	return s.storageUsecase.GetURL(objectName)
}

func (s *CommunityService) uploadImage(ctx context.Context, header *multipart.FileHeader, uploadType string) (string, error) {
	return helper.UploadImage(ctx, s.storageUsecase, header, uploadType)
}

func (s *CommunityService) validateCategoryID(categoryID *uuid.UUID) error {
	if categoryID == nil || *categoryID == uuid.Nil {
		return errors.New("category is required")
	}
	if _, err := s.categoryRepo.FindByID(*categoryID); err != nil {
		return errors.New("category not found")
	}
	return nil
}

func (s *CommunityService) ensureCommunityNameAvailable(name string, excludeID *uint) error {
	exists, err := s.communityRepo.ExistsByName(name, excludeID)
	if err != nil {
		return err
	}
	if exists {
		return errors.New("community name already taken")
	}
	return nil
}

func (s *CommunityService) hydrateCommunityCategory(community *communitymodel.Community) {
	if community == nil || community.CategoryID == nil {
		if community != nil {
			community.Category = nil
		}
		return
	}
	category, err := s.categoryRepo.FindByID(*community.CategoryID)
	if err != nil {
		community.Category = nil
		return
	}
	community.Category = category
}
