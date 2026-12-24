package ctrlshared

import (
	"context"
	"fmt"
	"log"
	"runtime/debug"
	"strconv"
	"sync"
	"sync/atomic"

	"github.com/gofiber/fiber/v2"

	threadmodel "github.com/sunibgram/domain/model/thread"
	threadmediamodel "github.com/sunibgram/domain/model/thread_media"
	threadsvciface "github.com/sunibgram/domain/service/thread"
	threadmediasvciface "github.com/sunibgram/domain/service/thread_media"
	threadpollsvciface "github.com/sunibgram/domain/service/thread_poll"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	"github.com/sunibgram/infrastructure/cache"
	dtoutils "github.com/sunibgram/webapi/dto/_shared"
	threaddto "github.com/sunibgram/webapi/dto/thread"
	webapiutils "github.com/sunibgram/webapi/utils"
)

// Posts turns posts into responses. Every endpoint that shows posts uses it, so a post looks the
// same in every list.
type Posts struct {
	Threads  threadsvciface.IThreadService
	Media    threadmediasvciface.IThreadMediaService
	Profiles userprofilesvciface.IUserProfileService
	Polls    threadpollsvciface.IThreadPollService
	Cache    *cache.Cache
}

// ParseCursor reads where a list of posts continues. An empty cursor is the first page.
func ParseCursor(ctx *fiber.Ctx) (cursor string, limit int) {
	return ctx.Query("cursor"), ctx.QueryInt("limit", 20)
}

// ParsePageCursor is for lists that are read page by page. Their cursor is the number of the next page.
func ParsePageCursor(ctx *fiber.Ctx) (page, limit int) {
	page, _ = strconv.Atoi(ctx.Query("cursor"))
	return max(page, 1), min(max(ctx.QueryInt("limit", 20), 1), 100)
}

// NextPage is the meta part of such a list. A page that is not full is the last one.
func NextPage(page, limit, got int) fiber.Map {
	if got < limit {
		return fiber.Map{}
	}
	return fiber.Map{"next_cursor": strconv.Itoa(page + 1)}
}

// SendPage writes one page of posts, or the error that stopped it.
func (p Posts) SendPage(ctx *fiber.Ctx, viewerID uint, page *threadmodel.Page, err error) error {
	if err != nil {
		return HandleServiceError(ctx, err)
	}
	return ctx.JSON(p.Page(page, viewerID))
}

// SendNew answers with the post that was just made, so the app can show it without loading a list
// again. The post exists even when it cannot be read back yet, so that is not an error.
func (p Posts) SendNew(ctx *fiber.Ctx, viewerID, threadID uint) error {
	ctx.Status(fiber.StatusCreated)
	thread, err := p.Threads.GetByID(viewerID, threadID)
	if err != nil {
		return ctx.JSON(fiber.Map{"id": threadID})
	}
	return ctx.JSON(p.Items([]threadmodel.Thread{*thread}, nil, viewerID)[0])
}

func (p Posts) Page(page *threadmodel.Page, viewerID uint) threaddto.PaginatedFeedResponse {
	data := p.Items(page.Threads, page.Parents, viewerID)
	for i := range page.Threads {
		if page.Threads[i].IsArchived() {
			data[i].ArchiveRule = page.Threads[i].ArchiveRule
		}
	}
	for i := range page.ActionAt {
		at := dtoutils.Wrap(page.ActionAt[i])
		data[i].ActionAt = &at
	}
	for i := range page.Reasons {
		data[i].Reason = &page.Reasons[i]
	}
	return threaddto.PaginatedFeedResponse{Data: data, Meta: threaddto.PostListMeta{NextCursor: page.NextCursor}}
}

// SendMediaPage writes only the photos and videos of a page, for grids.
func (p Posts) SendMediaPage(ctx *fiber.Ctx, page *threadmodel.Page, err error) error {
	if err != nil {
		return HandleServiceError(ctx, err)
	}
	ids := make([]uint, len(page.Threads))
	for i, t := range page.Threads {
		ids[i] = t.ThreadID
	}
	media := p.mediaByThread(ids)
	fb := webapiutils.FeedBuilder{Media: p.Media}
	data := make([]threaddto.MediaOnlyItem, len(ids))
	for i, id := range ids {
		data[i] = threaddto.MediaOnlyItem{ThreadID: id, Media: fb.ToMediaResponses(media[id])}
	}
	return ctx.JSON(threaddto.PaginatedMediaOnlyResponse{Data: data, Meta: threaddto.PostListMeta{NextCursor: page.NextCursor}})
}

// PinFirst shows a pinned post once: on top of the first page, and nowhere else in the list. It
// reports whether the first item of the page is that post.
func (p Posts) PinFirst(page *threadmodel.Page, viewerID, pinnedID uint, firstPage bool) bool {
	if pinnedID == 0 {
		return false
	}
	for i, t := range page.Threads {
		if t.ThreadID == pinnedID {
			page.Threads = append(page.Threads[:i], page.Threads[i+1:]...)
			page.Parents = append(page.Parents[:i], page.Parents[i+1:]...)
			break
		}
	}
	if !firstPage {
		return false
	}
	pinned, err := p.Threads.GetByID(viewerID, pinnedID)
	if err != nil {
		return false
	}
	page.Threads = append([]threadmodel.Thread{*pinned}, page.Threads...)
	page.Parents = append([]*threadmodel.Thread{nil}, page.Parents...)
	return true
}

// Items builds the posts. parents may be nil. A viewer of 0 sees no flags of their own.
func (p Posts) Items(threads []threadmodel.Thread, parents []*threadmodel.Thread, viewerID uint) []threaddto.FeedItemResponse {
	var ids, authorIDs []uint
	add := func(t *threadmodel.Thread) {
		ids = append(ids, t.ThreadID)
		authorIDs = append(authorIDs, t.UserID)
	}
	for i := range threads {
		add(&threads[i])
		if orig := threads[i].OriginalThread; orig != nil {
			add(orig)
		}
	}
	for _, parent := range parents {
		if parent != nil {
			add(parent)
		}
	}
	quoted := p.quotedBy(threads, parents, viewerID)
	for _, q := range quoted {
		if q != nil {
			add(q)
		}
	}
	fb := webapiutils.FeedBuilder{
		Media: p.Media, ThreadSvc: p.Threads, PollSvc: p.Polls, ProfileSvc: p.Profiles, Cache: p.Cache,
	}
	if viewerID != 0 {
		fb.ViewerID = &viewerID
	}
	var media map[uint][]threadmediamodel.ThreadMedia
	// Each fills other fields of fb.
	together(
		func() { media = p.mediaByThread(ids) },
		func() { fb.LoadAvatarsForUserIDs(authorIDs) },
		func() { fb.LoadViewerFlagsForThreads(context.Background(), threads) },
		func() { fb.LoadPollsForThreadIDs(ids) },
	)

	quoteOf := func(t *threadmodel.Thread) *threaddto.FeedQuote {
		if !t.IsQuote() {
			return nil
		}
		post, exists := quoted[*t.OriginalThreadID]
		quote := &threaddto.FeedQuote{ID: *t.OriginalThreadID, Deleted: !exists}
		if post != nil {
			quote.Post = fb.ToParentContext(post, media[post.ThreadID])
		}
		return quote
	}

	data := make([]threaddto.FeedItemResponse, len(threads))
	for i := range threads {
		shown := threads[i].Shown()
		data[i] = fb.ToFeedItem(&threads[i], media[shown.ThreadID])
		data[i].Quote = quoteOf(shown)
		if i < len(parents) && parents[i] != nil {
			data[i].ParentContext = fb.ToParentContext(parents[i], media[parents[i].ThreadID])
			data[i].ParentContext.Quote = quoteOf(parents[i])
		}
	}
	return data
}

// together runs all at once and waits. A panic goes on in the caller, where the request catches it.
func together(all ...func()) {
	var wait sync.WaitGroup
	var broken atomic.Value
	for _, f := range all {
		wait.Add(1)
		go func() {
			defer wait.Done()
			defer func() {
				if p := recover(); p != nil {
					broken.Store(fmt.Sprintf("%v\n%s", p, debug.Stack()))
				}
			}()
			f()
		}()
	}
	wait.Wait()
	if p := broken.Load(); p != nil {
		panic(p)
	}
}

// quotedBy loads what the posts on a page quote, as this viewer may see it.
func (p Posts) quotedBy(threads []threadmodel.Thread, parents []*threadmodel.Thread, viewerID uint) map[uint]*threadmodel.Thread {
	var ids []uint
	add := func(t *threadmodel.Thread) {
		if t != nil && t.IsQuote() {
			ids = append(ids, *t.OriginalThreadID)
		}
	}
	for i := range threads {
		add(threads[i].Shown())
	}
	for _, parent := range parents {
		add(parent)
	}
	if len(ids) == 0 {
		return nil
	}
	quoted, err := p.Threads.Quoted(viewerID, ids)
	if err != nil {
		log.Printf("load quoted posts: %v", err)
		// Nil means not available. A missing one would say that its author deleted it.
		quoted = make(map[uint]*threadmodel.Thread, len(ids))
		for _, id := range ids {
			quoted[id] = nil
		}
	}
	return quoted
}

func (p Posts) mediaByThread(ids []uint) map[uint][]threadmediamodel.ThreadMedia {
	all, _ := p.Media.GetByThreadIDs(ids)
	byThread := make(map[uint][]threadmediamodel.ThreadMedia, len(ids))
	for _, m := range all {
		byThread[m.ThreadID] = append(byThread[m.ThreadID], m)
	}
	return byThread
}
