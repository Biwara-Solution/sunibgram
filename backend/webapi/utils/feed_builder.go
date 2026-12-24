package utils

import (
	"context"
	"encoding/json"
	"fmt"
	"log"
	"time"

	threadmodel "github.com/sunibgram/domain/model/thread"
	threadmediamodel "github.com/sunibgram/domain/model/thread_media"
	threadpollmodel "github.com/sunibgram/domain/model/thread_poll"
	usermodel "github.com/sunibgram/domain/model/user"
	cacherepoiface "github.com/sunibgram/domain/repository/cache"
	threadsvciface "github.com/sunibgram/domain/service/thread"
	threadmediasvciface "github.com/sunibgram/domain/service/thread_media"
	threadpollsvciface "github.com/sunibgram/domain/service/thread_poll"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	"github.com/sunibgram/infrastructure/cache"
	dtoutils "github.com/sunibgram/webapi/dto/_shared"
	threaddto "github.com/sunibgram/webapi/dto/thread"
	threadmediadto "github.com/sunibgram/webapi/dto/thread_media"
	threadpolldto "github.com/sunibgram/webapi/dto/thread_poll"
)

const avatarCacheTTL = time.Hour

type avatarCacheProvider interface {
	AvatarCacheRepository() cacherepoiface.ICacheRepository
}

type FeedBuilder struct {
	Media         threadmediasvciface.IThreadMediaService
	ThreadSvc     threadsvciface.IThreadService
	PollSvc       threadpollsvciface.IThreadPollService
	ProfileSvc    userprofilesvciface.IUserProfileService
	Cache         *cache.Cache
	ViewerID      *uint
	avatarCache   map[uint]string
	facultyCache  map[uint]*threaddto.FeedAuthorFaculty
	flags         map[uint]threadmodel.ViewerFlags
	pollsLoaded   bool
	pollsByThread map[uint]*threadpollmodel.ThreadPoll
	pollUserVotes map[uint]uint
}

func avatarCacheKey(userID uint) string {
	return fmt.Sprintf("user:%d:avatar", userID)
}

func (fb FeedBuilder) ToMediaResponses(media []threadmediamodel.ThreadMedia) []threadmediadto.ThreadMediaResponse {
	result := make([]threadmediadto.ThreadMediaResponse, len(media))
	for i, m := range media {
		result[i] = threadmediadto.ThreadMediaResponse{MediaID: m.MediaID, URL: fb.Media.GetURL(m.ObjectName), Width: m.Width, Height: m.Height}
	}
	return result
}

func CommunityField(t *threadmodel.Thread) *threaddto.FeedCommunity {
	if t.CommunityID != nil && t.Community != nil {
		return &threaddto.FeedCommunity{ID: t.Community.CommunityID, Name: t.Community.Name}
	}
	return nil
}

func EventFields(t *threadmodel.Thread) (*string, *string) {
	if len(t.ThreadEvents) == 0 {
		return nil, nil
	}
	event := t.ThreadEvents[0].Event
	if event.ID == "" {
		return nil, nil
	}
	return &event.ID, &event.Title
}

func (fb *FeedBuilder) avatarCacheRepo() cacherepoiface.ICacheRepository {
	provider, ok := fb.ProfileSvc.(avatarCacheProvider)
	if !ok {
		return nil
	}
	return provider.AvatarCacheRepository()
}

// LoadAvatarsForUserIDs batch-fetches avatar URLs and faculty for the given user IDs.
// Avatar and profile_meta caches are independent (different keys, different TTLs) and resolved
// in separate passes so a hot avatar cache does not mask a stale or missing profile_meta entry.
func (fb *FeedBuilder) LoadAvatarsForUserIDs(userIDs []uint) {
	if fb.ProfileSvc == nil || len(userIDs) == 0 {
		return
	}
	if fb.avatarCache == nil {
		fb.avatarCache = make(map[uint]string)
	}
	if fb.facultyCache == nil {
		fb.facultyCache = make(map[uint]*threaddto.FeedAuthorFaculty)
	}
	seen := make(map[uint]struct{}, len(userIDs))
	needed := make([]uint, 0, len(userIDs))
	for _, id := range userIDs {
		if _, dup := seen[id]; dup {
			continue
		}
		seen[id] = struct{}{}
		needed = append(needed, id)
	}
	if len(needed) == 0 {
		return
	}
	ctx := context.Background()
	cacheRepo := fb.avatarCacheRepo()

	fb.resolveAvatars(ctx, cacheRepo, needed)
	fb.resolveProfileMeta(needed)
}

func (fb *FeedBuilder) resolveAvatars(ctx context.Context, cacheRepo cacherepoiface.ICacheRepository, needed []uint) {
	avatarMisses := make([]uint, 0, len(needed))
	pending := make([]uint, 0, len(needed))
	pendingKeys := make([]string, 0, len(needed))
	for _, id := range needed {
		if _, cached := fb.avatarCache[id]; cached {
			continue
		}
		if cacheRepo == nil {
			avatarMisses = append(avatarMisses, id)
			continue
		}
		pending = append(pending, id)
		pendingKeys = append(pendingKeys, avatarCacheKey(id))
	}
	if len(pending) > 0 {
		hits, err := cacheRepo.MGet(ctx, pendingKeys)
		if err != nil {
			avatarMisses = append(avatarMisses, pending...)
		} else {
			for i, id := range pending {
				raw, ok := hits[pendingKeys[i]]
				if !ok {
					avatarMisses = append(avatarMisses, id)
					continue
				}
				var avatarURL string
				if err := json.Unmarshal(raw, &avatarURL); err != nil {
					avatarMisses = append(avatarMisses, id)
					continue
				}
				fb.avatarCache[id] = avatarURL
			}
		}
	}
	if len(avatarMisses) == 0 {
		return
	}
	profiles, err := fb.ProfileSvc.GetProfiles(avatarMisses)
	if err != nil {
		return
	}
	missed := make(map[uint]struct{}, len(avatarMisses))
	for _, id := range avatarMisses {
		missed[id] = struct{}{}
	}
	writes := make(map[string]any, len(avatarMisses))
	for _, p := range profiles {
		delete(missed, p.UserID)
		avatarURL := ""
		if p.AvatarObjectName != "" {
			avatarURL = fb.ProfileSvc.GetURL(p.AvatarObjectName)
		}
		fb.avatarCache[p.UserID] = avatarURL
		if cacheRepo != nil {
			writes[avatarCacheKey(p.UserID)] = avatarURL
		}
	}
	for id := range missed {
		fb.avatarCache[id] = ""
		if cacheRepo != nil {
			writes[avatarCacheKey(id)] = ""
		}
	}
	if cacheRepo != nil && len(writes) > 0 {
		_ = cacheRepo.MSet(ctx, writes, avatarCacheTTL)
	}
}

func (fb *FeedBuilder) resolveProfileMeta(needed []uint) {
	metaMisses := fb.loadProfileMetaFromCache(needed)
	if len(metaMisses) == 0 {
		return
	}
	faculties, errFac := fb.ProfileSvc.GetUserFaculties(metaMisses)
	if errFac == nil {
		for _, id := range metaMisses {
			if _, ok := fb.facultyCache[id]; !ok {
				fb.facultyCache[id] = nil
			}
		}
		for _, uf := range faculties {
			fb.facultyCache[uf.UserID] = &threaddto.FeedAuthorFaculty{
				FacultyID:   uf.FacultyID,
				FacultyName: uf.Faculty.FacultyName,
			}
		}
	}
	if errFac == nil {
		fb.writeProfileMetaToCache(metaMisses)
	}
}

const profileMetaTTL = 24 * time.Hour

type profileMetaCacheEntry struct {
	FacultyID   uint   `json:"faculty_id,omitempty"`
	FacultyName string `json:"faculty_name,omitempty"`
	HasFaculty  bool   `json:"has_faculty"`
}

// ProfileMetaCacheKey is the Redis key for cached faculty per user.
// Exported so repository invalidation paths can target it.
func ProfileMetaCacheKey(userID uint) string {
	return fmt.Sprintf("user:meta:%d", userID)
}

func (fb *FeedBuilder) loadProfileMetaFromCache(userIDs []uint) (missing []uint) {
	if fb.Cache == nil {
		missing = make([]uint, 0, len(userIDs))
		for _, id := range userIDs {
			if _, ok := fb.facultyCache[id]; ok {
				continue
			}
			missing = append(missing, id)
		}
		return missing
	}
	ctx := context.Background()
	pending := make([]uint, 0, len(userIDs))
	pendingKeys := make([]string, 0, len(userIDs))
	for _, id := range userIDs {
		if _, ok := fb.facultyCache[id]; ok {
			continue
		}
		pending = append(pending, id)
		pendingKeys = append(pendingKeys, ProfileMetaCacheKey(id))
	}
	if len(pending) == 0 {
		return nil
	}
	hits, err := fb.Cache.MGet(ctx, pendingKeys)
	if err != nil {
		return pending
	}
	for i, id := range pending {
		raw, ok := hits[pendingKeys[i]]
		if !ok {
			missing = append(missing, id)
			continue
		}
		var entry profileMetaCacheEntry
		if err := json.Unmarshal(raw, &entry); err != nil {
			missing = append(missing, id)
			continue
		}
		if entry.HasFaculty {
			fb.facultyCache[id] = &threaddto.FeedAuthorFaculty{
				FacultyID:   entry.FacultyID,
				FacultyName: entry.FacultyName,
			}
		} else {
			fb.facultyCache[id] = nil
		}
	}
	return missing
}

func (fb *FeedBuilder) writeProfileMetaToCache(userIDs []uint) {
	if fb.Cache == nil {
		return
	}
	ctx := context.Background()
	entries := make(map[string]any, len(userIDs))
	for _, id := range userIDs {
		entry := profileMetaCacheEntry{}
		if f, ok := fb.facultyCache[id]; ok && f != nil {
			entry.HasFaculty = true
			entry.FacultyID = f.FacultyID
			entry.FacultyName = f.FacultyName
		}
		entries[ProfileMetaCacheKey(id)] = entry
	}
	_ = fb.Cache.MSet(ctx, entries, profileMetaTTL)
}

// AuthorField builds a FeedAuthor from a User.
// Faculty comes from the FeedBuilder cache (loaded fresh from DB via LoadAvatarsForUserIDs)
// rather than the embedded User struct, which may be stale from a thread list cache.
func (fb FeedBuilder) AuthorField(u usermodel.User) threaddto.FeedAuthor {
	a := threaddto.FeedAuthor{
		ID:        u.UserID,
		Name:      u.Name,
		Username:  u.UserName,
		AvatarURL: fb.avatarCache[u.UserID],
	}
	if f, ok := fb.facultyCache[u.UserID]; ok {
		a.Faculty = f
	} else if u.UserFaculty != nil {
		// fallback: use embedded struct if cache not populated
		a.Faculty = &threaddto.FeedAuthorFaculty{
			FacultyID:   u.UserFaculty.FacultyID,
			FacultyName: u.UserFaculty.Faculty.FacultyName,
		}
	}
	return a
}

func (fb FeedBuilder) pollFor(t *threadmodel.Thread) *threadpolldto.PollResponse {
	if !fb.pollsLoaded || fb.PollSvc == nil || len(fb.pollsByThread) == 0 {
		return nil
	}
	poll, ok := fb.pollsByThread[t.Shown().ThreadID]
	if !ok || poll == nil {
		return nil
	}
	var voted *uint
	if v, ok := fb.pollUserVotes[poll.PollID]; ok {
		voted = &v
	}
	return threadpolldto.BuildPollResponse(poll, voted, fb.PollSvc.GetImageURL)
}

// LoadPollsForThreadIDs batch-fetches polls and the viewer's votes.
func (fb *FeedBuilder) LoadPollsForThreadIDs(threadIDs []uint) {
	if fb.PollSvc == nil {
		return
	}
	seen := make(map[uint]struct{}, len(threadIDs))
	deduped := make([]uint, 0, len(threadIDs))
	for _, id := range threadIDs {
		if id == 0 {
			continue
		}
		if _, ok := seen[id]; ok {
			continue
		}
		seen[id] = struct{}{}
		deduped = append(deduped, id)
	}
	fb.pollsLoaded = true
	if len(deduped) == 0 {
		return
	}
	var viewerID uint
	if fb.ViewerID != nil {
		viewerID = *fb.ViewerID
	}
	polls, votes, err := fb.PollSvc.GetForThreads(deduped, viewerID)
	if err != nil {
		return
	}
	fb.pollsByThread = polls
	fb.pollUserVotes = votes
}

// LoadViewerFlagsForThreads loads what the viewer already did with these posts: liked, saved,
// reposted, pinned, following its author. A repost shows the flags of the post behind it.
func (fb *FeedBuilder) LoadViewerFlagsForThreads(ctx context.Context, threads []threadmodel.Thread) {
	if fb.ViewerID == nil || fb.ThreadSvc == nil {
		return
	}
	ids := make([]uint, len(threads))
	for i := range threads {
		ids[i] = threads[i].Shown().ThreadID
	}
	flags, err := fb.ThreadSvc.ViewerFlags(ctx, *fb.ViewerID, ids)
	if err != nil {
		log.Printf("load viewer flags: %v", err)
	}
	fb.flags = flags
}

func (fb FeedBuilder) ToFeedItem(t *threadmodel.Thread, media []threadmediamodel.ThreadMedia) threaddto.FeedItemResponse {
	if t.Type == threadmodel.ThreadTypeRepost && t.OriginalThread != nil {
		orig := t.OriginalThread
		repostedAt := dtoutils.Wrap(t.CreatedAt)
		flags := fb.flags[orig.ThreadID]
		eventID, eventName := EventFields(orig)
		return threaddto.FeedItemResponse{
			Type:               string(threadmodel.ThreadTypeRepost),
			ID:                 t.ThreadID,
			ParentID:           orig.ParentID,
			RootID:             orig.RootID,
			EventID:            eventID,
			EventName:          eventName,
			Community:          CommunityField(orig),
			Content:            orig.Content,
			ReplyPermission:    string(orig.ReplyPermission),
			CreatedAt:          dtoutils.Wrap(orig.CreatedAt),
			UpdatedAt:          dtoutils.Wrap(orig.UpdatedAt),
			TimeAgo:            TimeAgo(orig.CreatedAt),
			RepostedAt:         &repostedAt,
			RepostedByID:       &t.UserID,
			RepostedByUsername: t.User.UserName,
			RepostedByName:     t.User.Name,
			OriginalThreadID:   &orig.ThreadID,
			Author:             fb.AuthorField(orig.User),
			Stats:              fb.stats(orig),
			Media:              fb.ToMediaResponses(media),
			Poll:               fb.pollFor(t),
			IsLiked:            flags.Liked,
			IsBookmarked:       flags.Saved,
			IsReposted:         flags.Reposted,
			IsPinned:           flags.Pinned,
			IsFollowing:        flags.Following,
			CannotReply:        flags.CannotReply,
			EndsAt:             endsAt(orig),
		}
	}
	flags := fb.flags[t.ThreadID]
	eventID, eventName := EventFields(t)
	return threaddto.FeedItemResponse{
		Type:            string(t.Type),
		ID:              t.ThreadID,
		ParentID:        t.ParentID,
		RootID:          t.RootID,
		EventID:         eventID,
		EventName:       eventName,
		Community:       CommunityField(t),
		Content:         t.Content,
		ReplyPermission: string(t.ReplyPermission),
		CreatedAt:       dtoutils.Wrap(t.CreatedAt),
		UpdatedAt:       dtoutils.Wrap(t.UpdatedAt),
		TimeAgo:         TimeAgo(t.CreatedAt),
		Author:          fb.AuthorField(t.User),
		Stats:           fb.stats(t),
		Media:           fb.ToMediaResponses(media),
		Poll:            fb.pollFor(t),
		IsLiked:         flags.Liked,
		IsBookmarked:    flags.Saved,
		IsReposted:      flags.Reposted,
		IsPinned:        flags.Pinned,
		IsFollowing:     flags.Following,
		CannotReply:     flags.CannotReply,
		EndsAt:          endsAt(t),
	}
}

// stats leaves out the numbers of a 24-hour post for everyone but its author.
func (fb FeedBuilder) stats(t *threadmodel.Thread) threaddto.FeedStats {
	if t.IsDayPost() && (fb.ViewerID == nil || *fb.ViewerID != t.UserID) {
		return threaddto.FeedStats{}
	}
	return threaddto.FeedStats{Likes: t.LikeCount, Reposts: t.RepostCount, Bookmarks: t.BookmarkCount, Comments: t.CommentCount, Shares: t.ShareCount}
}

func endsAt(t *threadmodel.Thread) *dtoutils.FormattedTime {
	if !t.IsDayPost() || t.ArchivedAt == nil {
		return nil
	}
	at := dtoutils.Wrap(*t.ArchivedAt)
	return &at
}

// ToParentContext builds the post that a reply answers.
func (fb FeedBuilder) ToParentContext(p *threadmodel.Thread, media []threadmediamodel.ThreadMedia) *threaddto.FeedParentContext {
	eventID, eventName := EventFields(p)
	return &threaddto.FeedParentContext{
		ID:              p.ThreadID,
		ParentID:        p.ParentID,
		RootID:          p.RootID,
		EventID:         eventID,
		EventName:       eventName,
		Community:       CommunityField(p),
		Author:          fb.AuthorField(p.User),
		Content:         p.Content,
		ReplyPermission: string(p.ReplyPermission),
		Media:           fb.ToMediaResponses(media),
		Poll:            fb.pollFor(p),
		Stats:           fb.stats(p),
		CreatedAt:       dtoutils.Wrap(p.CreatedAt),
		UpdatedAt:       dtoutils.Wrap(p.UpdatedAt),
	}
}
