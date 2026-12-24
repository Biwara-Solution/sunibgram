package threaduc

import (
	"context"
	"errors"
	"slices"
	"strings"

	"github.com/sunibgram/application/helper"
	communitymodel "github.com/sunibgram/domain/model/community"
	exploremodel "github.com/sunibgram/domain/model/explore"
	threadmodel "github.com/sunibgram/domain/model/thread"
	usermodel "github.com/sunibgram/domain/model/user"
)

// GetByID returns one post, or "thread not found" when the viewer may not see it.
func (s *ThreadService) GetByID(viewerID, id uint) (*threadmodel.Thread, error) {
	visible, err := s.threadRepo.CanSee(viewerID, id)
	if err != nil {
		return nil, err
	}
	if !visible {
		return nil, errors.New("thread not found")
	}
	return s.threadRepo.FindByID(id)
}

// List returns one page of posts. A closed community or a private profile gives an error, so the
// app can say why the list is empty.
func (s *ThreadService) List(ctx context.Context, viewerID uint, filter threadmodel.ListFilter, cursor string, limit int) (*threadmodel.Page, error) {
	if filter.CommunityID != 0 {
		if err := s.ensureCommunityThreadAccess(filter.CommunityID, viewerID); err != nil {
			return nil, err
		}
	}
	if filter.AuthorID != 0 {
		if err := s.CanViewUserThreads(ctx, viewerID, filter.AuthorID); err != nil {
			return nil, err
		}
	}
	return s.threadRepo.List(ctx, viewerID, filter, cursor, helper.NormalizeLimit(limit, 20))
}

func (s *ThreadService) Archived(ctx context.Context, userID uint, query, cursor string, limit int) (*threadmodel.Page, error) {
	return s.threadRepo.List(ctx, userID, threadmodel.ListFilter{Archived: true, Query: query}, cursor, helper.NormalizeLimit(limit, 20))
}

func (s *ThreadService) ForYou(ctx context.Context, viewerID uint, cursor string, limit int) (*threadmodel.Page, error) {
	return s.threadRepo.ForYou(ctx, viewerID, cursor, helper.NormalizeLimit(limit, 20))
}

func (s *ThreadService) ViewerFlags(ctx context.Context, viewerID uint, threadIDs []uint) (map[uint]threadmodel.ViewerFlags, error) {
	return s.threadRepo.ViewerFlags(ctx, viewerID, threadIDs)
}

func (s *ThreadService) Reactions(ctx context.Context, viewerID, threadID uint, kind, cursor string, limit int) ([]threadmodel.Reaction, string, int64, error) {
	thread, err := s.threadRepo.FindVisible(viewerID, threadID)
	if err != nil {
		return nil, "", 0, err
	}
	if thread.IsDayPost() && thread.UserID != viewerID {
		return nil, "", 0, errors.New("forbidden")
	}
	reactions, next, err := s.threadRepo.Reactions(ctx, viewerID, thread.ThreadID, kind, cursor, limit)
	if err != nil {
		return nil, "", 0, err
	}
	ids := make([]uint, len(reactions))
	for i := range reactions {
		ids[i] = reactions[i].UserID
	}
	users, err := s.userRepo.FindByIDs(ids)
	if err != nil {
		return nil, "", 0, err
	}
	for i := range reactions {
		if at := slices.IndexFunc(users, func(u usermodel.User) bool { return u.UserID == reactions[i].UserID }); at >= 0 {
			reactions[i].User = users[at]
		}
	}
	if cursor != "" {
		return reactions, next, 0, nil
	}
	quotes, err := s.threadRepo.CountQuotes(ctx, viewerID, thread.ThreadID)
	return reactions, next, quotes, err
}

func (s *ThreadService) Quotes(ctx context.Context, viewerID, threadID uint, cursor string, limit int) (*threadmodel.Page, error) {
	thread, err := s.threadRepo.FindVisible(viewerID, threadID)
	if err != nil {
		return nil, err
	}
	return s.threadRepo.List(ctx, viewerID, threadmodel.ListFilter{QuoteOf: thread.ThreadID}, cursor, helper.NormalizeLimit(limit, 20))
}

func (s *ThreadService) Quoted(viewerID uint, ids []uint) (map[uint]*threadmodel.Thread, error) {
	posts, err := s.threadRepo.FindByIDs(ids)
	if err != nil {
		return nil, err
	}
	visible, err := s.threadRepo.VisibleIDs(viewerID, ids)
	if err != nil {
		return nil, err
	}
	quoted := make(map[uint]*threadmodel.Thread, len(posts))
	for i := range posts {
		quoted[posts[i].ThreadID] = nil
		if slices.Contains(visible, posts[i].ThreadID) {
			quoted[posts[i].ThreadID] = &posts[i]
		}
	}
	return quoted, nil
}

func (s *ThreadService) CountNew(ctx context.Context, viewerID, sinceID uint) (int64, error) {
	return s.threadRepo.CountNew(ctx, viewerID, sinceID)
}

func (s *ThreadService) LastID(ctx context.Context) (uint, error) {
	return s.threadRepo.LastID(ctx)
}

func (s *ThreadService) MarkSeen(ctx context.Context, viewerID uint, seen []threadmodel.SeenPost) error {
	return s.threadRepo.MarkSeen(ctx, viewerID, seen)
}

func (s *ThreadService) MarkVisit(ctx context.Context, viewerID, threadID uint, followed bool) error {
	return s.threadRepo.MarkVisit(ctx, viewerID, threadID, followed)
}

func (s *ThreadService) Hide(viewerID, threadID uint) error {
	thread, err := s.threadRepo.FindVisible(viewerID, threadID)
	if err != nil {
		return err
	}
	return s.threadRepo.Hide(viewerID, thread.ThreadID)
}

func (s *ThreadService) Unhide(viewerID, threadID uint) error {
	return s.threadRepo.Unhide(viewerID, threadID)
}

// GetChain returns an open post. The first page holds the posts it answers, the post, what its
// author added below it, and the first replies by others. Later pages hold more replies.
func (s *ThreadService) GetChain(ctx context.Context, viewerID, threadID uint, sort threadmodel.ListSort, cursor string, limit int) (*threadmodel.Page, error) {
	thread, err := s.threadRepo.FindVisible(viewerID, threadID)
	if err != nil {
		if why, whyErr := s.threadRepo.WhyHidden(viewerID, threadID); whyErr == nil && why != nil {
			return nil, why
		}
		return nil, err
	}
	replies, err := s.threadRepo.List(ctx, viewerID, threadmodel.ListFilter{
		ParentID:    thread.ThreadID,
		NotAuthorID: thread.UserID,
		Sort:        sort,
	}, cursor, helper.NormalizeLimit(limit, 20))
	if err != nil || cursor != "" {
		return replies, err
	}
	page, err := s.threadRepo.FindAround(ctx, viewerID, thread.ThreadID)
	if err != nil {
		return nil, err
	}
	page.Threads = append(page.Threads, replies.Threads...)
	page.Parents = append(page.Parents, replies.Parents...)
	page.NextCursor = replies.NextCursor
	return page, nil
}

func (s *ThreadService) CanViewUserThreads(ctx context.Context, requesterID, targetUserID uint) error {
	if s.blockRepo != nil && requesterID != 0 && requesterID != targetUserID {
		blocked, err := s.blockRepo.IsBlocked(requesterID, targetUserID)
		if err != nil {
			return err
		}
		if blocked {
			return errors.New("blocked")
		}
	}
	return CanViewPrivateUser(ctx, s.settingsRepo, s.followRepo, &requesterID, targetUserID)
}

func (s *ThreadService) GetMentionUsers(ctx context.Context, userID uint, query string, limit int) ([]exploremodel.ExploreUserResult, error) {
	query = strings.TrimSpace(query)
	if query == "" {
		return []exploremodel.ExploreUserResult{}, nil
	}
	return s.followRepo.SearchMentionUsers(ctx, userID, query)
}

func (s *ThreadService) ensureCommunityThreadAccess(communityID, userID uint) error {
	community, err := s.communityRepo.FindByID(communityID)
	if err != nil {
		return errors.New("community not found")
	}
	if community.Visibility == communitymodel.CommunityVisibilityPublic {
		return nil
	}
	if _, err := s.memberRepo.FindMember(communityID, userID); err != nil {
		return errors.New("forbidden")
	}
	return nil
}
