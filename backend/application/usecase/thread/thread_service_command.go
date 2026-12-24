package threaduc

import (
	"context"
	"errors"
	"log"
	"maps"
	"slices"
	"strings"
	"unicode/utf8"

	"github.com/google/uuid"

	"github.com/sunibgram/application/helper"
	communitymodel "github.com/sunibgram/domain/model/community"
	notificationmodel "github.com/sunibgram/domain/model/notification"
	threadmodel "github.com/sunibgram/domain/model/thread"
)

func (s *ThreadService) Create(ctx context.Context, userID uint, content string, parentID *uint, eventID *string, replyPermission *string) (*threadmodel.Thread, error) {
	return s.createThread(ctx, userID, content, parentID, eventID, replyPermission, false)
}

func (s *ThreadService) CreateEventThread(ctx context.Context, userID uint, content string, parentID *uint, eventID *string, replyPermission *string, isOfficial bool) (*threadmodel.Thread, error) {
	if eventID == nil || *eventID == "" {
		return nil, errors.New("event_id is required")
	}
	if isOfficial {
		event, err := s.eventRepo.FindByID(*eventID)
		if err != nil {
			return nil, errors.New("event not found")
		}
		if event.UserID != userID {
			return nil, errors.New("forbidden")
		}
	}
	return s.createThread(ctx, userID, content, parentID, eventID, replyPermission, isOfficial)
}

func (s *ThreadService) createThread(ctx context.Context, userID uint, content string, parentID *uint, eventID *string, replyPermission *string, isOfficial bool) (*threadmodel.Thread, error) {
	content = strings.TrimSpace(content)
	if utf8.RuneCountInString(content) > 500 {
		return nil, errors.New("content must be 500 characters or less")
	}
	if err := s.requireEventApproved(eventID); err != nil {
		return nil, err
	}
	if err := s.requireEventJoined(userID, eventID); err != nil {
		return nil, err
	}

	threadType := threadmodel.ThreadTypePost
	var rootID *uint
	var parent *threadmodel.Thread

	var communityID *uint

	resolvedReplyPerm := threadmodel.ReplyPermissionEveryone
	if replyPermission != nil && *replyPermission != "" {
		if !threadmodel.IsValidReplyPermission(*replyPermission) {
			return nil, errors.New("invalid reply_permission")
		}
		if parentID != nil {
			return nil, errors.New("reply_permission can only be set on root threads")
		}
		resolvedReplyPerm = threadmodel.ReplyPermission(*replyPermission)
	}

	if parentID != nil {
		foundParent, err := s.threadRepo.FindByID(*parentID)
		if err != nil {
			return nil, errors.New("parent thread not found")
		}
		parent = foundParent
		if parent.UserID != userID {
			// Block check: can't reply to a thread by someone in a mutual block.
			if s.blockRepo != nil {
				blocked, err := s.blockRepo.IsBlocked(userID, parent.UserID)
				if err != nil {
					return nil, err
				}
				if blocked {
					return nil, errors.New("blocked")
				}
			}
			isPrivate, err := s.settingsRepo.IsUserPrivate(ctx, parent.UserID)
			if err != nil {
				return nil, err
			}
			if isPrivate {
				following, err := s.followRepo.Exists(userID, parent.UserID)
				if err != nil {
					return nil, err
				}
				if !following {
					return nil, errors.New("this account is private")
				}
			}
		}
		threadType = threadmodel.ThreadTypeReply
		if parent.RootID == nil {
			rootID = &parent.ThreadID
		} else {
			rootID = parent.RootID
		}
		if err := s.enforceReplyPermission(parent, rootID, userID); err != nil {
			return nil, err
		}
		if parent.CommunityID != nil {
			community, err := s.communityRepo.FindByID(*parent.CommunityID)
			if err != nil {
				return nil, errors.New("community not found")
			}
			if community.Visibility == communitymodel.CommunityVisibilityPrivate {
				if _, err := s.memberRepo.FindMember(*parent.CommunityID, userID); err != nil {
					return nil, errors.New("you must be a member of the community to reply")
				}
			}
			communityID = parent.CommunityID
		}
	}

	thread := &threadmodel.Thread{
		UserID:          userID,
		Type:            threadType,
		Content:         content,
		ReplyPermission: resolvedReplyPerm,
		ParentID:        parentID,
		RootID:          rootID,
		CommunityID:     communityID,
		EventID:         eventID,
		IsOfficial:      isOfficial,
	}
	if err := s.threadRepo.Save(thread); err != nil {
		return nil, err
	}
	if err := s.persistThreadHashtags(ctx, thread.ThreadID, content, false); err != nil {
		return nil, err
	}
	if parentID != nil {
		counterThreadID := *parentID
		if rootID != nil {
			counterThreadID = *rootID
		}
		if s.eventRepo != nil {
			if err := s.eventRepo.PatchEventCounterByThreadID(ctx, counterThreadID, "thread_count", 1); err != nil {
				log.Printf("reply event trending boost failed: %v", err)
			}
		}
	}
	if parent != nil {
		helper.Notify(s.notification, notificationmodel.TypeReply, userID, thread.ThreadID, parent.UserID)
		helper.NotifyMentioned(s.notification, s.userRepo, notificationmodel.TypeMention, userID, thread.ThreadID, content, parent.UserID)
	} else {
		helper.NotifyMentioned(s.notification, s.userRepo, notificationmodel.TypeMention, userID, thread.ThreadID, content)
	}
	return thread, nil
}

func (s *ThreadService) CreateCommunityThread(ctx context.Context, communityID, userID uint, content string, eventID *string) (*threadmodel.Thread, error) {
	content = strings.TrimSpace(content)
	if utf8.RuneCountInString(content) > 500 {
		return nil, errors.New("content must be 500 characters or less")
	}
	if err := s.requireEventApproved(eventID); err != nil {
		return nil, err
	}
	if err := s.requireEventJoined(userID, eventID); err != nil {
		return nil, err
	}
	if _, err := s.communityRepo.FindByID(communityID); err != nil {
		return nil, errors.New("community not found")
	}
	if _, err := s.memberRepo.FindMember(communityID, userID); err != nil {
		return nil, errors.New("forbidden")
	}
	thread := &threadmodel.Thread{
		UserID:      userID,
		CommunityID: &communityID,
		Type:        threadmodel.ThreadTypePost,
		Content:     content,
		EventID:     eventID,
	}
	if err := s.threadRepo.Save(thread); err != nil {
		return nil, err
	}
	if err := s.persistThreadHashtags(ctx, thread.ThreadID, content, false); err != nil {
		return nil, err
	}
	helper.NotifyMentioned(s.notification, s.userRepo, notificationmodel.TypeMention, userID, thread.ThreadID, content)
	return thread, nil
}

func (s *ThreadService) Update(ctx context.Context, id, userID uint, content string) (*threadmodel.Thread, error) {
	content = strings.TrimSpace(content)
	if utf8.RuneCountInString(content) > 500 {
		return nil, errors.New("content must be 500 characters or less")
	}
	thread, err := s.threadRepo.FindByID(id)
	if err != nil {
		return nil, errors.New("thread not found")
	}
	if thread.UserID != userID {
		return nil, errors.New("forbidden")
	}
	if thread.Type == threadmodel.ThreadTypeRepost {
		return nil, errors.New("cannot edit a repost")
	}
	thread.Content = content
	if err := s.threadRepo.Update(thread); err != nil {
		return nil, err
	}
	if err := s.persistThreadHashtags(ctx, thread.ThreadID, content, true); err != nil {
		return nil, err
	}
	return thread, nil
}

func (s *ThreadService) Delete(ctx context.Context, id, userID uint) error {
	thread, err := s.threadRepo.FindByID(id)
	if err != nil {
		return errors.New("thread not found")
	}
	if thread.UserID != userID {
		return errors.New("forbidden")
	}
	return s.delete(ctx, thread)
}

// RemoveFromCommunity takes a post out of the community and leaves it on the profile of its author.
// A post from a private community would then be public, and a reply has no place of its own, so
// these are deleted.
func (s *ThreadService) RemoveFromCommunity(ctx context.Context, communityID, adminID, threadID uint) error {
	community, err := s.communityRepo.FindByID(communityID)
	if err != nil {
		return errors.New("community not found")
	}
	if admin, err := s.memberRepo.FindMember(communityID, adminID); err != nil || !admin.IsAdmin() {
		return errors.New("forbidden")
	}
	thread, err := s.threadRepo.FindByID(threadID)
	if err != nil || thread.CommunityID == nil || *thread.CommunityID != communityID {
		return errors.New("thread not found")
	}
	if community.Visibility == communitymodel.CommunityVisibilityPrivate || thread.ParentID != nil {
		return s.delete(ctx, thread)
	}
	return s.threadRepo.LeaveCommunity(threadID)
}

func (s *ThreadService) delete(ctx context.Context, thread *threadmodel.Thread) error {
	id := thread.ThreadID
	if err := s.threadRepo.Delete(id); err != nil {
		return err
	}
	if thread.ParentID != nil || thread.RootID != nil {
		counterThreadID := id
		if thread.RootID != nil {
			counterThreadID = *thread.RootID
		} else if thread.ParentID != nil {
			counterThreadID = *thread.ParentID
		}
		if s.eventRepo != nil {
			if err := s.eventRepo.PatchEventCounterByThreadID(ctx, counterThreadID, "thread_count", -1); err != nil {
				log.Printf("reply event trending decrement failed: %v", err)
			}
		}
	}
	return nil
}

func (s *ThreadService) Repost(ctx context.Context, userID, threadID uint) error {
	original, err := s.threadRepo.FindVisible(userID, threadID)
	if err != nil {
		return err
	}
	threadID = original.ThreadID
	if original.UserID != userID {
		private, err := s.settingsRepo.IsUserPrivate(ctx, original.UserID)
		if err != nil {
			return err
		}
		if private {
			return errors.New("posts from private accounts can't be reposted")
		}
	}
	exists, err := s.threadRepo.ExistsRepost(userID, threadID)
	if err != nil {
		return err
	}
	if exists {
		return nil
	}
	repost := &threadmodel.Thread{
		UserID:           userID,
		Type:             threadmodel.ThreadTypeRepost,
		Content:          "",
		OriginalThreadID: &original.ThreadID,
		CommunityID:      original.CommunityID,
	}
	if err := s.threadRepo.Save(repost); err != nil {
		// Two taps at once: the database keeps one repost, so the second tap is already done.
		if done, checkErr := s.threadRepo.ExistsRepost(userID, threadID); checkErr == nil && done {
			return nil
		}
		return err
	}
	helper.Notify(s.notification, notificationmodel.TypeRepost, userID, threadID, original.UserID)
	return nil
}

func (s *ThreadService) Unrepost(ctx context.Context, userID, threadID uint) error {
	exists, err := s.threadRepo.ExistsRepost(userID, threadID)
	if err != nil {
		return err
	}
	if !exists {
		return nil
	}
	if err := s.threadRepo.DeleteRepost(userID, threadID); err != nil {
		return err
	}
	return nil
}

func (s *ThreadService) enforceReplyPermission(parent *threadmodel.Thread, rootID *uint, replierID uint) error {
	root := parent
	if rootID != nil && *rootID != parent.ThreadID {
		fetched, err := s.threadRepo.FindByID(*rootID)
		if err != nil {
			return errors.New("root thread not found")
		}
		root = fetched
	}
	if root.UserID == replierID {
		return nil
	}
	switch root.ReplyPermission {
	case threadmodel.ReplyPermissionEveryone, "":
		return nil
	case threadmodel.ReplyPermissionFollowing:
		authorFollowsReplier, err := s.followRepo.Exists(root.UserID, replierID)
		if err != nil {
			return err
		}
		if !authorFollowsReplier {
			return errors.New("not allowed to reply to this thread")
		}
		return nil
	case threadmodel.ReplyPermissionMutual:
		authorFollowsReplier, err := s.followRepo.Exists(root.UserID, replierID)
		if err != nil {
			return err
		}
		replierFollowsAuthor, err := s.followRepo.Exists(replierID, root.UserID)
		if err != nil {
			return err
		}
		if !authorFollowsReplier || !replierFollowsAuthor {
			return errors.New("not allowed to reply to this thread")
		}
		return nil
	default:
		return errors.New("not allowed to reply to this thread")
	}
}

func (s *ThreadService) UpdateReplyPermission(ctx context.Context, threadID, userID uint, replyPermission string) error {
	if !threadmodel.IsValidReplyPermission(replyPermission) {
		return errors.New("invalid reply_permission")
	}
	thread, err := s.threadRepo.FindByID(threadID)
	if err != nil {
		return errors.New("thread not found")
	}
	if thread.UserID != userID {
		return errors.New("forbidden")
	}
	if thread.Type != threadmodel.ThreadTypePost {
		return errors.New("reply_permission can only be set on root threads")
	}
	return s.threadRepo.UpdateReplyPermission(threadID, threadmodel.ReplyPermission(replyPermission))
}

func validateThreadEventID(eventID *string) error {
	if eventID == nil {
		return nil
	}
	if _, err := uuid.Parse(*eventID); err != nil {
		return errors.New("invalid event id")
	}
	return nil
}

func (s *ThreadService) requireEventApproved(eventID *string) error {
	if err := validateThreadEventID(eventID); err != nil {
		return err
	}
	if eventID == nil {
		return nil
	}
	event, err := s.eventRepo.FindByID(*eventID)
	if err != nil {
		return errors.New("event not found")
	}
	if event.Status != "approved" {
		return errors.New("event is not approved")
	}
	return nil
}

func (s *ThreadService) requireEventJoined(userID uint, eventID *string) error {
	if eventID == nil || s.eventPartRepo == nil {
		return nil
	}
	joined, err := s.eventPartRepo.Exists(userID, *eventID)
	if err != nil {
		return err
	}
	if !joined {
		return errors.New("you must join the event before posting")
	}
	return nil
}

func (s *ThreadService) persistThreadHashtags(ctx context.Context, threadID uint, content string, replace bool) error {
	names := helper.ExtractHashtags(content)
	if len(names) == 0 && !replace {
		return nil
	}
	idsByName, err := s.hashtagRepo.UpsertHashtags(ctx, names)
	if err != nil {
		return err
	}
	return s.hashtagRepo.SetForThread(ctx, threadID, slices.Collect(maps.Values(idsByName)))
}
