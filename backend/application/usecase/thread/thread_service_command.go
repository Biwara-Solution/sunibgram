package threaduc

import (
	"context"
	"errors"
	"log"
	"maps"
	"slices"
	"strings"
	"time"
	"unicode/utf8"

	"github.com/google/uuid"

	"github.com/sunibgram/application/helper"
	communitymodel "github.com/sunibgram/domain/model/community"
	communitymembermodel "github.com/sunibgram/domain/model/community_member"
	notificationmodel "github.com/sunibgram/domain/model/notification"
	threadmodel "github.com/sunibgram/domain/model/thread"
	threadmediamodel "github.com/sunibgram/domain/model/thread_media"
	threadpollmodel "github.com/sunibgram/domain/model/thread_poll"
	usersettingsmodel "github.com/sunibgram/domain/model/user_settings"
)

func (s *ThreadService) Create(ctx context.Context, userID uint, content string, parentID, quoteID *uint, eventID *string, replyPermission *string, forADay bool, media []threadmediamodel.ThreadMedia, poll *threadpollmodel.ThreadPoll) (*threadmodel.Thread, error) {
	content = strings.TrimSpace(content)
	if utf8.RuneCountInString(content) > 500 {
		return nil, errors.New("content must be 500 characters or less")
	}
	if err := s.canPostToEvent(ctx, userID, eventID); err != nil {
		return nil, err
	}

	quoted, err := s.findQuoted(userID, parentID, quoteID)
	if err != nil {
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
		if forADay {
			return nil, errors.New("a reply cannot be a 24-hour post")
		}
		if parent.IsDayPost() {
			return nil, errors.New("answer a 24-hour post with a message")
		}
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
			} else if banned, err := s.memberRepo.IsBanned(*parent.CommunityID, userID); err != nil {
				return nil, err
			} else if banned {
				return nil, errors.New(communitymembermodel.BannedMessage)
			}
			communityID = parent.CommunityID
		}
		if visible, err := s.threadRepo.CanSee(userID, parent.ThreadID); err != nil {
			return nil, err
		} else if !visible {
			return nil, errors.New("parent thread not found")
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
	}
	if forADay {
		ends, rule := time.Now().Add(threadmodel.DayPostLasts), threadmodel.ArchivedAfterDay
		thread.ArchivedAt, thread.ArchiveRule = &ends, &rule
	}
	if quoted != nil {
		thread.OriginalThreadID = &quoted.ThreadID
	}
	if err := s.threadRepo.SaveWith(thread, media, poll); err != nil {
		return nil, err
	}
	s.persistThreadHashtags(ctx, thread.ThreadID, content, false)
	if parent != nil {
		helper.Notify(s.notification, notificationmodel.TypeReply, userID, thread.ThreadID, parent.UserID)
		helper.NotifyMentioned(s.notification, s.userRepo, notificationmodel.TypeMention, userID, thread.ThreadID, content, parent.UserID)
	} else {
		s.notifyAboutPost(thread, quoted)
	}
	return thread, nil
}

// findQuoted loads the post a new post shows under its own words. Nil when it quotes nothing.
func (s *ThreadService) findQuoted(userID uint, parentID, quoteID *uint) (*threadmodel.Thread, error) {
	if quoteID == nil {
		return nil, nil
	}
	if parentID != nil {
		return nil, errors.New("a reply cannot quote a post")
	}
	quoted, err := s.threadRepo.FindVisible(userID, *quoteID)
	if err == nil && quoted.IsDayPost() && quoted.UserID != userID {
		return nil, errors.New("only the author can quote a 24-hour post")
	}
	return quoted, err
}

func (s *ThreadService) notifyAboutPost(thread, quoted *threadmodel.Thread) {
	var told []uint
	if quoted != nil {
		told = append(told, quoted.UserID)
		helper.Notify(s.notification, notificationmodel.TypeQuote, thread.UserID, thread.ThreadID, quoted.UserID)
	}
	helper.NotifyMentioned(s.notification, s.userRepo, notificationmodel.TypeMention, thread.UserID, thread.ThreadID, thread.Content, told...)
}

func (s *ThreadService) CreateCommunityThread(ctx context.Context, communityID, userID uint, content string, quoteID *uint, eventID *string, media []threadmediamodel.ThreadMedia, poll *threadpollmodel.ThreadPoll) (*threadmodel.Thread, error) {
	content = strings.TrimSpace(content)
	if utf8.RuneCountInString(content) > 500 {
		return nil, errors.New("content must be 500 characters or less")
	}
	if err := s.canPostToEvent(ctx, userID, eventID); err != nil {
		return nil, err
	}
	if _, err := s.communityRepo.FindByID(communityID); err != nil {
		return nil, errors.New("community not found")
	}
	if _, err := s.memberRepo.FindMember(communityID, userID); err != nil {
		return nil, errors.New("forbidden")
	}
	quoted, err := s.findQuoted(userID, nil, quoteID)
	if err != nil {
		return nil, err
	}
	thread := &threadmodel.Thread{
		UserID:      userID,
		CommunityID: &communityID,
		Type:        threadmodel.ThreadTypePost,
		Content:     content,
		EventID:     eventID,
	}
	if quoted != nil {
		thread.OriginalThreadID = &quoted.ThreadID
	}
	if err := s.threadRepo.SaveWith(thread, media, poll); err != nil {
		return nil, err
	}
	s.persistThreadHashtags(ctx, thread.ThreadID, content, false)
	s.notifyAboutPost(thread, quoted)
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
	s.persistThreadHashtags(ctx, thread.ThreadID, content, true)
	return thread, nil
}

func (s *ThreadService) Delete(ctx context.Context, id, userID uint) error {
	if _, err := s.findOwn(id, userID); err != nil {
		return err
	}
	return s.threadRepo.Delete(id)
}

func (s *ThreadService) findOwn(id, userID uint) (*threadmodel.Thread, error) {
	thread, err := s.threadRepo.FindByID(id)
	if err != nil {
		return nil, errors.New("thread not found")
	}
	if thread.UserID != userID {
		return nil, errors.New("forbidden")
	}
	return thread, nil
}

func (s *ThreadService) Archive(id, userID uint) error {
	thread, err := s.findOwn(id, userID)
	if err != nil {
		return err
	}
	if thread.Type != threadmodel.ThreadTypePost {
		return errors.New("only your own posts can be archived")
	}
	if thread.IsArchived() {
		return nil
	}
	return s.threadRepo.Archive(id)
}

func (s *ThreadService) Restore(id, userID uint) error {
	thread, err := s.findOwn(id, userID)
	if err != nil || !thread.IsArchived() {
		return err
	}
	if thread.IsDayPost() && time.Since(thread.CreatedAt) >= threadmodel.DayPostLasts {
		return errors.New("a 24-hour post cannot come back")
	}
	return s.threadRepo.Restore(id)
}

func (s *ThreadService) CountOld(ctx context.Context, userID uint, days int) (int64, error) {
	if err := usersettingsmodel.ValidateArchiveAfter(days); err != nil {
		return 0, err
	}
	return s.threadRepo.CountOld(ctx, userID, days)
}

func (s *ThreadService) ArchiveAfter(ctx context.Context, userID uint, days int) error {
	if err := usersettingsmodel.ValidateArchiveAfter(days); err != nil {
		return err
	}
	if err := s.settingsRepo.SetArchiveAfter(ctx, userID, days); err != nil || days == 0 {
		return err
	}
	return s.threadRepo.ArchiveOld(ctx, userID)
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
		return s.threadRepo.Delete(thread.ThreadID)
	}
	return s.threadRepo.LeaveCommunity(threadID)
}

func (s *ThreadService) Repost(ctx context.Context, userID, threadID uint) error {
	original, err := s.threadRepo.FindVisible(userID, threadID)
	if err != nil {
		return err
	}
	threadID = original.ThreadID
	if original.UserID != userID {
		if original.IsDayPost() {
			return errors.New("only the author can repost a 24-hour post")
		}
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
	if thread.CommunityID != nil {
		return errors.New("members can reply in a community")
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

// canPostToEvent lets the organiser and the people who joined post to an event.
func (s *ThreadService) canPostToEvent(ctx context.Context, userID uint, eventID *string) error {
	if err := validateThreadEventID(eventID); err != nil || eventID == nil {
		return err
	}
	event, err := s.eventRepo.Find(ctx, *eventID, userID, false)
	if err != nil {
		return err
	}
	if event.Status != threadmodel.EventApproved {
		return errors.New("event is not open")
	}
	if !event.IsJoined && event.UserID != userID {
		return errors.New("you must join the event before posting")
	}
	return nil
}

// persistThreadHashtags only writes a log line when it fails. The post is saved by then, and "try again"
// would make a second one.
func (s *ThreadService) persistThreadHashtags(ctx context.Context, threadID uint, content string, replace bool) {
	names := helper.ExtractHashtags(content)
	if len(names) == 0 && !replace {
		return
	}
	idsByName, err := s.hashtagRepo.UpsertHashtags(ctx, names)
	if err == nil {
		err = s.hashtagRepo.SetForThread(ctx, threadID, slices.Collect(maps.Values(idsByName)))
	}
	if err != nil {
		log.Printf("topics of post %d not saved: %v", threadID, err)
	}
}
