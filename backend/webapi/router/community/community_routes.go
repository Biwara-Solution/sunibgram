package communityroute

import (
	"github.com/gofiber/fiber/v2"

	communityctrl "github.com/sunibgram/webapi/controller/community"
	communitypinctrl "github.com/sunibgram/webapi/controller/community_pin"
	communityrequestctrl "github.com/sunibgram/webapi/controller/community_request"
	communityrulectrl "github.com/sunibgram/webapi/controller/community_rule"
	communitythreadpinctrl "github.com/sunibgram/webapi/controller/community_thread_pin"
)

func RegisterCommunityRoutes(
	api fiber.Router,
	communityCtrl *communityctrl.CommunityController,
	memberCtrl *communityctrl.CommunityMemberController,
	requestCtrl *communityrequestctrl.CommunityRequestController,
	communityThreadCtrl *communityctrl.CommunityThreadController,
	ruleCtrl *communityrulectrl.CommunityRuleController,
	pinCtrl *communitythreadpinctrl.CommunityThreadPinController,
	communityPinCtrl *communitypinctrl.CommunityPinController,
	auth, once fiber.Handler,
) {
	api.Get("/communities/:id/rules", ruleCtrl.List)

	communities := api.Group("/communities", auth)

	//communities
	communities.Post("/", communityCtrl.Create)

	communities.Get("/:id", communityCtrl.GetByID)
	communities.Put("/:id", communityCtrl.Update)
	communities.Delete("/:id", communityCtrl.Delete)

	//community members
	communities.Post("/:id/join", memberCtrl.Join)
	communities.Delete("/:id/leave", memberCtrl.Leave)
	communities.Get("/:id/members", memberCtrl.GetPeople)
	communities.Delete("/:id/members/:userId", memberCtrl.RemoveMember)
	communities.Patch("/:id/members/:userId/role", memberCtrl.UpdateRole)
	communities.Get("/:id/bans", memberCtrl.GetBanned)
	communities.Put("/:id/bans/:userId", memberCtrl.Ban)
	communities.Delete("/:id/bans/:userId", memberCtrl.LiftBan)

	//community join requests
	communities.Post("/:id/requests", requestCtrl.Send)
	communities.Delete("/:id/requests", requestCtrl.Cancel)
	communities.Get("/:id/requests", requestCtrl.GetPending)
	communities.Post("/:id/requests/:userId/approve", requestCtrl.Approve)
	communities.Post("/:id/requests/:userId/decline", requestCtrl.Decline)
	communities.Post("/:communityID/threads", once, communityThreadCtrl.CreateCommunityThread)
	communities.Get("/:id/threads", communityThreadCtrl.GetCommunityThreads)
	communities.Get("/:id/threads/media", communityThreadCtrl.GetCommunityThreadMedia)
	communities.Delete("/:id/threads/:threadId", communityThreadCtrl.RemoveThread)

	//community thread pin
	communities.Post("/:id/threads/:threadId/pin", pinCtrl.Pin)
	communities.Delete("/:id/threads/:threadId/unpin", pinCtrl.Unpin)

	//community pin (user-level favorites)
	communities.Post("/:id/pin", communityPinCtrl.Pin)
	communities.Delete("/:id/unpin", communityPinCtrl.Unpin)
}
