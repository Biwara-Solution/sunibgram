package threadroute

import (
	"github.com/gofiber/fiber/v2"

	bookmarkctrl "github.com/sunibgram/webapi/controller/bookmark"
	likectrl "github.com/sunibgram/webapi/controller/like"
	repostctrl "github.com/sunibgram/webapi/controller/repost"
	threadctrl "github.com/sunibgram/webapi/controller/thread"
	threadpinctrl "github.com/sunibgram/webapi/controller/thread_pin"
)

func RegisterThreadRoutes(
	api fiber.Router,
	threadCtrl *threadctrl.ThreadController,
	likeCtrl *likectrl.LikeController,
	bookmarkCtrl *bookmarkctrl.BookmarkController,
	threadPinCtrl *threadpinctrl.ThreadPinController,
	repostCtrl *repostctrl.RepostController,
	auth, once fiber.Handler,
) {
	api.Get("/likes", auth, likeCtrl.GetMyLikes)
	api.Get("/bookmarks", auth, bookmarkCtrl.GetMyBookmarks)

	threads := api.Group("/threads")
	threads.Get("/mention", auth, threadCtrl.Mention)
	threads.Get("/", auth, threadCtrl.GetRoots)

	threadsAuth := api.Group("/threads", auth)
	threadsAuth.Post("/", once, threadCtrl.Create)
	threadsAuth.Get("/feed/new-count", threadCtrl.GetNewFeedCount)
	threadsAuth.Post("/seen", threadCtrl.MarkSeen)
	threadsAuth.Post("/:id/visit", threadCtrl.Visit)
	threadsAuth.Post("/:id/hide", threadCtrl.Hide)
	threadsAuth.Delete("/:id/hide", threadCtrl.Unhide)
	threadsAuth.Get("/following", threadCtrl.GetFollowingFeed)
	threadsAuth.Get("/faculty", threadCtrl.GetFacultyThreads)
	threadsAuth.Get("/archive", threadCtrl.GetArchive)
	threadsAuth.Get("/archive/old", threadCtrl.CountOld)
	threadsAuth.Put("/archive/after", threadCtrl.ArchiveAfter)
	threadsAuth.Post("/:id/archive", threadCtrl.Archive)
	threadsAuth.Delete("/:id/archive", threadCtrl.Restore)
	threadsAuth.Get("/user/:userId/media", threadCtrl.GetMyMediaThread)
	threadsAuth.Get("/user/:userID", threadCtrl.GetMyPosts)
	threadsAuth.Get("/user/:userID/replies", threadCtrl.GetMyReplies)
	threadsAuth.Get("/user/:userID/reposts", threadCtrl.GetUserReposts)
	threadsAuth.Get("/:id", threadCtrl.GetByID)
	threadsAuth.Get("/:id/chain", threadCtrl.GetChain)
	threadsAuth.Get("/:id/reactions", threadCtrl.GetReactions)
	threadsAuth.Get("/:id/quotes", threadCtrl.GetQuotes)
	threadsAuth.Put("/:id", threadCtrl.Update)
	threadsAuth.Patch("/:id/reply-permission", threadCtrl.UpdateReplyPermission)
	threadsAuth.Delete("/:id", threadCtrl.Delete)
	threadsAuth.Post("/:id/pin", threadPinCtrl.Pin)
	threadsAuth.Delete("/:id/unpin", threadPinCtrl.Unpin)

	threads.Post("/:id/like", likeCtrl.Like)
	threads.Delete("/:id/unlike", likeCtrl.Unlike)
	threads.Post("/:id/bookmark", bookmarkCtrl.Bookmark)
	threads.Delete("/:id/unbookmark", bookmarkCtrl.Unbookmark)
	threads.Post("/:id/repost", repostCtrl.Repost)
	threads.Delete("/:id/unrepost", repostCtrl.Unrepost)
}
