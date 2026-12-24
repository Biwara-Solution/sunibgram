package communityeventuc

import (
	"context"
	"errors"
	"strings"
	"unicode/utf8"

	"github.com/sunibgram/application/helper"
	storageuc "github.com/sunibgram/application/usecase/storage"
	communitymodel "github.com/sunibgram/domain/model/community"
	communityeventmodel "github.com/sunibgram/domain/model/community_event"
	communitymembermodel "github.com/sunibgram/domain/model/community_member"
	notificationmodel "github.com/sunibgram/domain/model/notification"
	communityrepoiface "github.com/sunibgram/domain/repository/community"
	communityeventrepoiface "github.com/sunibgram/domain/repository/community_event"
	communitymemberrepoiface "github.com/sunibgram/domain/repository/community_member"
	followrepoiface "github.com/sunibgram/domain/repository/follow"
	userrepoiface "github.com/sunibgram/domain/repository/user"
	communityeventsvciface "github.com/sunibgram/domain/service/community_event"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
)

const (
	communityEventBannerType = "community_event_banner"
	maxInvitees              = 200
)

type CommunityEventService struct {
	eventRepo      communityeventrepoiface.ICommunityEventRepository
	memberRepo     communitymemberrepoiface.ICommunityMemberRepository
	communityRepo  communityrepoiface.ICommunityRepository
	userRepo       userrepoiface.IUserRepository
	followRepo     followrepoiface.IFollowRepository
	storageUsecase *storageuc.StorageUsecase
	notification   notificationsvciface.INotificationService
}

func NewCommunityEventService(
	eventRepo communityeventrepoiface.ICommunityEventRepository,
	memberRepo communitymemberrepoiface.ICommunityMemberRepository,
	communityRepo communityrepoiface.ICommunityRepository,
	userRepo userrepoiface.IUserRepository,
	followRepo followrepoiface.IFollowRepository,
	storageUsecase *storageuc.StorageUsecase,
	notification notificationsvciface.INotificationService,
) communityeventsvciface.ICommunityEventService {
	return &CommunityEventService{
		eventRepo:      eventRepo,
		memberRepo:     memberRepo,
		communityRepo:  communityRepo,
		userRepo:       userRepo,
		followRepo:     followRepo,
		storageUsecase: storageUsecase,
		notification:   notification,
	}
}

func (s *CommunityEventService) isAdmin(communityID, userID uint) bool {
	member, err := s.memberRepo.FindMember(communityID, userID)
	if err != nil || member == nil {
		return false
	}
	return member.Role == communitymembermodel.CommunityMemberRoleAdmin
}

func (s *CommunityEventService) canSee(event *communityeventmodel.CommunityEvent, userID uint) bool {
	if s.isAdmin(event.CommunityID, userID) {
		return true
	}
	ok, err := s.eventRepo.IsInvitee(event.ID, userID)
	return err == nil && ok
}

// resolveInvitees drops repeated people. A private community can only invite its members.
func (s *CommunityEventService) resolveInvitees(community *communitymodel.Community, userIDs []uint) ([]uint, error) {
	if len(userIDs) > maxInvitees {
		return nil, errors.New("too many people: invite 200 at most")
	}
	seen := map[uint]bool{0: true}
	out := make([]uint, 0, len(userIDs))
	for _, uid := range userIDs {
		if seen[uid] {
			continue
		}
		seen[uid] = true
		if user, err := s.userRepo.FindByID(uid); err != nil || user == nil {
			return nil, errors.New("invalid invitee")
		}
		if community.Visibility == communitymodel.CommunityVisibilityPrivate {
			if _, err := s.memberRepo.FindMember(community.CommunityID, uid); err != nil {
				return nil, errors.New("invitee is not a member of this community")
			}
		} else if banned, err := s.memberRepo.IsBanned(community.CommunityID, uid); err != nil {
			return nil, err
		} else if banned {
			return nil, errors.New("invitee is banned from this community")
		}
		out = append(out, uid)
	}
	return out, nil
}

// SearchInviteeCandidates returns taggable users for the picker. PRIVATE
// communities search members only; PUBLIC communities search all users.
func (s *CommunityEventService) SearchInviteeCandidates(ctx context.Context, communityID, requesterID uint, query string) ([]communityeventsvciface.InviteeCandidate, error) {
	community, err := s.communityRepo.FindByID(communityID)
	if err != nil || community == nil {
		return nil, errors.New("community not found")
	}
	if !s.isAdmin(communityID, requesterID) {
		return nil, errors.New("forbidden: only community admins can tag people")
	}
	query = strings.TrimSpace(query)

	if community.Visibility == communitymodel.CommunityVisibilityPrivate {
		members, mErr := s.memberRepo.FindPeople(ctx, communityID, requesterID, "", query, false, 1, 10)
		if mErr != nil {
			return nil, mErr
		}
		out := make([]communityeventsvciface.InviteeCandidate, 0, len(members))
		for _, m := range members {
			out = append(out, communityeventsvciface.InviteeCandidate{
				UserID:           m.UserID,
				Username:         m.Username,
				Name:             m.Name,
				AvatarObjectName: m.AvatarObjectName,
			})
		}
		return out, nil
	}

	results, err := s.followRepo.SearchMentionUsers(ctx, requesterID, query)
	if err != nil {
		return nil, err
	}
	out := make([]communityeventsvciface.InviteeCandidate, 0, len(results))
	for _, r := range results {
		out = append(out, communityeventsvciface.InviteeCandidate{
			UserID:           r.UserID,
			Username:         r.Username,
			Name:             r.Name,
			AvatarObjectName: r.AvatarObjectName,
		})
	}
	return out, nil
}

func validateTextLimits(description, location string) error {
	if utf8.RuneCountInString(strings.TrimSpace(description)) > 2000 {
		return errors.New("description must be 2000 characters or less")
	}
	if utf8.RuneCountInString(strings.TrimSpace(location)) > 255 {
		return errors.New("location must be 255 characters or less")
	}
	return nil
}

func (s *CommunityEventService) Create(ctx context.Context, communityID, actorID uint, input communityeventsvciface.CreateCommunityEventInput) (*communityeventmodel.CommunityEvent, error) {
	if err := communityeventmodel.ValidateCommunityEventInput(input.Title, input.StartTime, input.EndTime); err != nil {
		return nil, err
	}
	if err := validateTextLimits(input.Description, input.Location); err != nil {
		return nil, err
	}
	community, err := s.communityRepo.FindByID(communityID)
	if err != nil || community == nil {
		return nil, errors.New("community not found")
	}
	if !s.isAdmin(communityID, actorID) {
		return nil, errors.New("forbidden: only community admins can create events")
	}
	inviteeIDs, err := s.resolveInvitees(community, input.InviteeUserIDs)
	if err != nil {
		return nil, err
	}

	event := &communityeventmodel.CommunityEvent{
		CommunityID:     communityID,
		CreatedByUserID: actorID,
		Title:           strings.TrimSpace(input.Title),
		Description:     strings.TrimSpace(input.Description),
		Location:        strings.TrimSpace(input.Location),
		StartTime:       input.StartTime.UTC(),
		EndTime:         input.EndTime.UTC(),
	}
	if input.Banner != nil {
		objName, uErr := helper.UploadImage(ctx, s.storageUsecase, input.Banner, communityEventBannerType)
		if uErr != nil {
			return nil, uErr
		}
		event.BannerObjectName = objName
	}
	if err := s.eventRepo.Save(event); err != nil {
		if event.BannerObjectName != "" {
			_ = s.storageUsecase.Delete(ctx, event.BannerObjectName)
		}
		return nil, err
	}
	added, err := s.eventRepo.ReplaceInvitees(event.ID, inviteeIDs)
	if err != nil {
		return nil, err
	}
	helper.Notify(s.notification, notificationmodel.TypeEventInvite, actorID, event.ID, added...)
	return event, nil
}

func (s *CommunityEventService) GetByID(ctx context.Context, eventID, requesterID uint) (*communityeventsvciface.CommunityEventDetail, error) {
	event, err := s.eventRepo.FindByID(eventID)
	if err != nil {
		return nil, errors.New("community event not found")
	}
	isAdmin := s.isAdmin(event.CommunityID, requesterID)
	isInvitee, _ := s.eventRepo.IsInvitee(eventID, requesterID)
	if !isAdmin && !isInvitee {
		return nil, errors.New("forbidden: you cannot view this event")
	}
	invitees, err := s.eventRepo.FindInvitees(eventID)
	if err != nil {
		return nil, err
	}
	reactions, err := s.eventRepo.FindReactionSummary(eventID)
	if err != nil {
		return nil, err
	}
	myReaction, _ := s.eventRepo.FindUserReaction(eventID, requesterID)
	var pinned *communityeventmodel.CommunityEventComment
	if event.PinnedCommentID != nil {
		pinned, _ = s.eventRepo.FindCommentByID(*event.PinnedCommentID)
	}
	return &communityeventsvciface.CommunityEventDetail{
		Event:          event,
		Invitees:       invitees,
		ReactionCounts: reactions,
		MyReaction:     myReaction,
		PinnedComment:  pinned,
		IsAdmin:        isAdmin,
		CanComment:     isAdmin || isInvitee,
	}, nil
}

func (s *CommunityEventService) GetByCommunity(ctx context.Context, communityID, requesterID uint, page, limit int) ([]communityeventmodel.CommunityEvent, error) {
	if _, err := s.communityRepo.FindByID(communityID); err != nil {
		return nil, errors.New("community not found")
	}
	isAdmin := s.isAdmin(communityID, requesterID)
	return s.eventRepo.FindVisibleByCommunity(communityID, requesterID, isAdmin, page, limit)
}

func (s *CommunityEventService) Update(ctx context.Context, eventID, actorID uint, input communityeventsvciface.CreateCommunityEventInput) (*communityeventmodel.CommunityEvent, error) {
	if err := communityeventmodel.ValidateCommunityEventInput(input.Title, input.StartTime, input.EndTime); err != nil {
		return nil, err
	}
	if err := validateTextLimits(input.Description, input.Location); err != nil {
		return nil, err
	}
	event, err := s.eventRepo.FindByID(eventID)
	if err != nil {
		return nil, errors.New("community event not found")
	}
	if !s.isAdmin(event.CommunityID, actorID) {
		return nil, errors.New("forbidden: only community admins can edit events")
	}
	community, err := s.communityRepo.FindByID(event.CommunityID)
	if err != nil || community == nil {
		return nil, errors.New("community not found")
	}

	var inviteeIDs []uint
	if input.InviteeUserIDs != nil {
		if inviteeIDs, err = s.resolveInvitees(community, input.InviteeUserIDs); err != nil {
			return nil, err
		}
	}

	event.Title = strings.TrimSpace(input.Title)
	event.Description = strings.TrimSpace(input.Description)
	event.Location = strings.TrimSpace(input.Location)
	event.StartTime = input.StartTime.UTC()
	event.EndTime = input.EndTime.UTC()

	if input.Banner != nil {
		if event.BannerObjectName, err = helper.UploadImage(ctx, s.storageUsecase, input.Banner, communityEventBannerType); err != nil {
			return nil, err
		}
	} else if input.ClearBanner {
		event.BannerObjectName = ""
	}
	if err := s.eventRepo.Update(event); err != nil {
		if input.Banner != nil {
			_ = s.storageUsecase.Delete(ctx, event.BannerObjectName)
		}
		return nil, err
	}
	if input.InviteeUserIDs == nil {
		return event, nil
	}
	added, err := s.eventRepo.ReplaceInvitees(event.ID, inviteeIDs)
	if err != nil {
		return nil, err
	}
	helper.Notify(s.notification, notificationmodel.TypeEventInvite, actorID, event.ID, added...)
	return event, nil
}

func (s *CommunityEventService) Delete(ctx context.Context, eventID, actorID uint) error {
	event, err := s.eventRepo.FindByID(eventID)
	if err != nil {
		return errors.New("community event not found")
	}
	if !s.isAdmin(event.CommunityID, actorID) {
		return errors.New("forbidden: only community admins can delete events")
	}
	return s.eventRepo.Delete(eventID)
}

func (s *CommunityEventService) AddComment(ctx context.Context, eventID, actorID uint, content string) (*communityeventmodel.CommunityEventComment, error) {
	if err := communityeventmodel.ValidateCommentContent(content); err != nil {
		return nil, err
	}
	event, err := s.eventRepo.FindByID(eventID)
	if err != nil {
		return nil, errors.New("community event not found")
	}
	if !s.canSee(event, actorID) {
		return nil, errors.New("forbidden: only tagged people can comment")
	}
	comment := &communityeventmodel.CommunityEventComment{
		CommunityEventID: eventID,
		UserID:           actorID,
		Content:          strings.TrimSpace(content),
	}
	if err := s.eventRepo.SaveComment(comment); err != nil {
		return nil, err
	}
	helper.NotifyMentioned(s.notification, s.userRepo, notificationmodel.TypeEventMention, actorID, eventID, comment.Content)
	if helper.HasTagAllMention(comment.Content) && s.isAdmin(event.CommunityID, actorID) {
		if invitees, iErr := s.eventRepo.FindInvitees(eventID); iErr == nil && len(invitees) > 0 {
			ids := make([]uint, 0, len(invitees))
			for _, inv := range invitees {
				ids = append(ids, inv.UserID)
			}
			helper.Notify(s.notification, notificationmodel.TypeEventMention, actorID, eventID, ids...)
		}
	}
	saved, err := s.eventRepo.FindCommentByID(comment.ID)
	if err != nil {
		return comment, nil
	}
	return saved, nil
}

func (s *CommunityEventService) UpdateComment(ctx context.Context, eventID, commentID, actorID uint, content string) (*communityeventmodel.CommunityEventComment, error) {
	if err := communityeventmodel.ValidateCommentContent(content); err != nil {
		return nil, err
	}
	comment, err := s.eventRepo.FindCommentByID(commentID)
	if err != nil || comment.CommunityEventID != eventID {
		return nil, errors.New("comment not found")
	}
	if comment.UserID != actorID {
		return nil, errors.New("forbidden: you cannot edit this comment")
	}
	event, err := s.eventRepo.FindByID(eventID)
	if err != nil {
		return nil, errors.New("community event not found")
	}
	if !s.canSee(event, actorID) {
		return nil, errors.New("forbidden: you cannot view this event")
	}
	comment.Content = strings.TrimSpace(content)
	if err := s.eventRepo.UpdateComment(comment); err != nil {
		return nil, err
	}
	saved, err := s.eventRepo.FindCommentByID(comment.ID)
	if err != nil {
		return comment, nil
	}
	return saved, nil
}

func (s *CommunityEventService) GetComments(ctx context.Context, eventID, requesterID uint, page, limit int) ([]communityeventmodel.CommunityEventComment, error) {
	event, err := s.eventRepo.FindByID(eventID)
	if err != nil {
		return nil, errors.New("community event not found")
	}
	if !s.canSee(event, requesterID) {
		return nil, errors.New("forbidden: you cannot view this event")
	}
	return s.eventRepo.FindComments(eventID, page, limit)
}

func (s *CommunityEventService) DeleteComment(ctx context.Context, eventID, commentID, actorID uint) error {
	comment, err := s.eventRepo.FindCommentByID(commentID)
	if err != nil {
		return errors.New("comment not found")
	}
	if comment.CommunityEventID != eventID {
		return errors.New("comment not found")
	}
	event, err := s.eventRepo.FindByID(eventID)
	if err != nil {
		return errors.New("community event not found")
	}
	if !s.isAdmin(event.CommunityID, actorID) && comment.UserID != actorID {
		return errors.New("forbidden: you cannot delete this comment")
	}
	return s.eventRepo.DeleteComment(commentID)
}

func (s *CommunityEventService) PinComment(ctx context.Context, eventID, commentID, actorID uint) error {
	event, err := s.eventRepo.FindByID(eventID)
	if err != nil {
		return errors.New("community event not found")
	}
	if !s.isAdmin(event.CommunityID, actorID) {
		return errors.New("forbidden: only community admins can pin comments")
	}
	comment, err := s.eventRepo.FindCommentByID(commentID)
	if err != nil || comment.CommunityEventID != eventID {
		return errors.New("comment not found")
	}
	return s.eventRepo.SetPinnedComment(eventID, &commentID)
}

func (s *CommunityEventService) UnpinComment(ctx context.Context, eventID, actorID uint) error {
	event, err := s.eventRepo.FindByID(eventID)
	if err != nil {
		return errors.New("community event not found")
	}
	if !s.isAdmin(event.CommunityID, actorID) {
		return errors.New("forbidden: only community admins can unpin comments")
	}
	return s.eventRepo.SetPinnedComment(eventID, nil)
}

func (s *CommunityEventService) SetReaction(ctx context.Context, eventID, actorID uint, emoji string) (string, error) {
	if err := communityeventmodel.ValidateEmoji(emoji); err != nil {
		return "", err
	}
	event, err := s.eventRepo.FindByID(eventID)
	if err != nil {
		return "", errors.New("community event not found")
	}
	if !s.canSee(event, actorID) {
		return "", errors.New("forbidden: you cannot react to this event")
	}
	emoji = strings.TrimSpace(emoji)
	current, _ := s.eventRepo.FindUserReaction(eventID, actorID)
	if current == emoji {
		if err := s.eventRepo.RemoveReaction(eventID, actorID); err != nil {
			return "", err
		}
		return "", nil
	}
	if err := s.eventRepo.UpsertReaction(eventID, actorID, emoji); err != nil {
		return "", err
	}
	return emoji, nil
}

func (s *CommunityEventService) RemoveReaction(ctx context.Context, eventID, actorID uint) error {
	event, err := s.eventRepo.FindByID(eventID)
	if err != nil {
		return errors.New("community event not found")
	}
	if !s.canSee(event, actorID) {
		return errors.New("forbidden: you cannot react to this event")
	}
	return s.eventRepo.RemoveReaction(eventID, actorID)
}

func (s *CommunityEventService) GetURL(objectName string) string {
	return s.storageUsecase.GetURL(objectName)
}
