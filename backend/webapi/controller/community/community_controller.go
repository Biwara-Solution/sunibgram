package communityctrl

import (
	"errors"
	"mime/multipart"
	"strconv"
	"strings"

	"github.com/gofiber/fiber/v2"
	"github.com/google/uuid"

	communitymodel "github.com/sunibgram/domain/model/community"
	communityrulemodel "github.com/sunibgram/domain/model/community_rule"
	communitysvciface "github.com/sunibgram/domain/service/community"
	communityrulesvciface "github.com/sunibgram/domain/service/community_rule"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	communitydto "github.com/sunibgram/webapi/dto/community"
	communityruledto "github.com/sunibgram/webapi/dto/community_rule"
)

type CommunityController struct {
	communityService communitysvciface.ICommunityService
	ruleService      communityrulesvciface.ICommunityRuleService
}

func NewCommunityController(communityService communitysvciface.ICommunityService, ruleService communityrulesvciface.ICommunityRuleService) *CommunityController {
	return &CommunityController{communityService: communityService, ruleService: ruleService}
}

func (c *CommunityController) Create(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	name := ctx.FormValue("name")
	description := ctrlshared.FormText(ctx, "description")
	rules := readRulesFromForm(ctx)
	categoryID, ok := parseRequiredFormUUID(ctx, "category_id", "category")
	if !ok {
		return nil
	}
	visibility := communitymodel.CommunityVisibility(ctx.FormValue("visibility"))

	var banner *multipart.FileHeader
	if f, err := ctx.FormFile("banner"); err == nil {
		banner = f
	}

	community, _, err := c.communityService.Create(
		ctx.UserContext(), claims.UserID,
		name, description, rules, categoryID, visibility,
		banner,
	)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusCreated).JSON(fiber.Map{"message": "community created successfully", "community_id": community.CommunityID})
}

func (c *CommunityController) Update(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}

	name := ctx.FormValue("name")
	description := ctrlshared.FormText(ctx, "description")
	keepRuleIDs, err := parseKeepRuleIDs(ctx)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	newRules := readNewRulesFromForm(ctx)
	categoryID, ok := parseRequiredFormUUID(ctx, "category_id", "category")
	if !ok {
		return nil
	}
	visibility := communitymodel.CommunityVisibility(ctx.FormValue("visibility"))
	clearBanner := ctx.FormValue("clear_banner") == "true"

	var banner *multipart.FileHeader
	if f, err := ctx.FormFile("banner"); err == nil {
		banner = f
	}
	if banner != nil && clearBanner {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "cannot upload banner and clear_banner simultaneously"})
	}

	if _, _, err := c.communityService.Update(
		ctx.UserContext(), id, claims.UserID,
		name, description, keepRuleIDs, newRules, categoryID, visibility,
		banner, clearBanner, ctx.FormValue("confirm_public") == "true",
	); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "community updated successfully"})
}

func (c *CommunityController) Delete(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}

	if err := c.communityService.Delete(ctx.UserContext(), id, claims.UserID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "community deleted successfully"})
}

func (c *CommunityController) GetByID(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	id, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}

	community, err := c.communityService.GetByID(id)
	if err != nil {
		return ctx.Status(fiber.StatusNotFound).JSON(authdto.ErrorResponse{Message: "community not found"})
	}
	role, requested, banned, err := c.communityService.GetMembership(id, claims.UserID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	rules, err := c.ruleService.ListByCommunity(id)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	res := communitydto.CommunityResponse{
		CommunityID: community.CommunityID,
		Name:        community.Name,
		Description: community.Description,
		Rules:       toRuleMiniResponses(rules),
		Visibility:  string(community.Visibility),
		BannerURL:   ctrlshared.BuildMediaURL(community.BannerObjectName, c.communityService.GetURL),
		MemberCount: community.MemberCount,
		Role:        string(role),
		IsRequested: requested,
		IsBanned:    banned,
	}
	if community.Category != nil {
		res.CategoryID = community.Category.ID.String()
		res.CategoryName = community.Category.Name
	}
	return ctx.JSON(res)
}

func toRuleMiniResponses(rules []communityrulemodel.CommunityRule) []communityruledto.CommunityRuleMiniResponse {
	out := make([]communityruledto.CommunityRuleMiniResponse, len(rules))
	for i := range rules {
		out[i] = communityruledto.CommunityRuleMiniResponse{
			ID:   rules[i].ID,
			Text: rules[i].Text,
		}
	}
	return out
}

func readRulesFromForm(ctx *fiber.Ctx) []string {
	form, err := ctx.MultipartForm()
	if err != nil || form == nil {
		return nil
	}
	return form.Value["rules"]
}

func readNewRulesFromForm(ctx *fiber.Ctx) []string {
	form, err := ctx.MultipartForm()
	if err != nil || form == nil {
		return nil
	}
	return form.Value["new_rules"]
}

func parseKeepRuleIDs(ctx *fiber.Ctx) ([]uint, error) {
	var values []string
	form, err := ctx.MultipartForm()
	if err == nil && form != nil {
		values = append(values, form.Value["keep_rule_ids"]...)
	}
	if len(values) == 0 {
		if raw := ctx.FormValue("keep_rule_ids"); raw != "" {
			values = append(values, raw)
		}
	}
	if len(values) == 0 {
		return nil, nil
	}
	ids := make([]uint, 0, len(values))
	for _, v := range values {
		for _, part := range strings.Split(v, ",") {
			part = strings.TrimSpace(part)
			if part == "" {
				continue
			}
			id, err := strconv.ParseUint(part, 10, 64)
			if err != nil || id == 0 {
				return nil, errors.New("invalid keep_rule_ids")
			}
			ids = append(ids, uint(id))
		}
	}
	return ids, nil
}

func parseRequiredFormUUID(ctx *fiber.Ctx, fieldName, entityName string) (*uuid.UUID, bool) {
	raw := ctx.FormValue(fieldName)
	if raw == "" {
		_ = ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: entityName + " is required"})
		return nil, false
	}
	id, err := uuid.Parse(raw)
	if err != nil {
		_ = ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid " + entityName + " id"})
		return nil, false
	}
	return &id, true
}
