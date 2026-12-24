package communityctrl

import (
	"strings"

	"github.com/gofiber/fiber/v2"

	communitymembermodel "github.com/sunibgram/domain/model/community_member"
	communitymembersvciface "github.com/sunibgram/domain/service/community_member"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	communitymemberdto "github.com/sunibgram/webapi/dto/community_member"
)

type CommunityMemberController struct {
	memberService  communitymembersvciface.ICommunityMemberService
	profileService userprofilesvciface.IUserProfileService
}

func NewCommunityMemberController(memberService communitymembersvciface.ICommunityMemberService, profileService userprofilesvciface.IUserProfileService) *CommunityMemberController {
	return &CommunityMemberController{memberService: memberService, profileService: profileService}
}

func (c *CommunityMemberController) Join(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}

	if err := c.memberService.Join(ctx.Context(), id, claims.UserID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "joined community successfully"})
}

func (c *CommunityMemberController) Leave(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}

	if err := c.memberService.Leave(ctx.Context(), id, claims.UserID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "left community successfully"})
}

func (c *CommunityMemberController) RemoveMember(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}

	targetID, ok := ctrlshared.ParseIDParam(ctx, "userId", "user")
	if !ok {
		return nil
	}

	if err := c.memberService.RemoveMember(ctx.Context(), id, claims.UserID, targetID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "member removed successfully"})
}

func (c *CommunityMemberController) GetPeople(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}

	role := communitymembermodel.CommunityMemberRole(strings.ToUpper(ctx.Query("role")))
	if role != "" && role != communitymembermodel.CommunityMemberRoleAdmin && role != communitymembermodel.CommunityMemberRoleMember {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid role"})
	}
	page, limit := ctrlshared.ParsePageCursor(ctx)
	people, err := c.memberService.GetPeople(ctx.Context(), id, claims.UserID, role, ctx.Query("q"), page, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	data := make([]communitymemberdto.CommunityPersonResponse, len(people))
	for i, p := range people {
		data[i] = communitymemberdto.CommunityPersonResponse{
			UserID:      p.UserID,
			Username:    p.Username,
			Name:        p.Name,
			AvatarURL:   ctrlshared.BuildMediaURL(p.AvatarObjectName, c.profileService.GetURL),
			Faculty:     p.FacultyName,
			Role:        string(p.Role),
			IsFollowing: p.IsFollowing,
			CanManage:   p.CanManage,
		}
	}
	return ctx.JSON(fiber.Map{"data": data, "meta": ctrlshared.NextPage(page, limit, len(people))})
}

func (c *CommunityMemberController) UpdateRole(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}

	targetID, ok := ctrlshared.ParseIDParam(ctx, "userId", "user")
	if !ok {
		return nil
	}

	var body struct {
		Role string `json:"role"`
	}
	if err := ctx.BodyParser(&body); err != nil || body.Role == "" {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "role is required"})
	}

	role := communitymembermodel.CommunityMemberRole(body.Role)
	if role != communitymembermodel.CommunityMemberRoleMember && role != communitymembermodel.CommunityMemberRoleAdmin {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid role"})
	}

	if err := c.memberService.UpdateRole(ctx.Context(), id, claims.UserID, targetID, role); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "role updated successfully"})
}
