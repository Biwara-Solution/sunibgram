package threadctrl

import (
	"strconv"
	"strings"

	"github.com/gofiber/fiber/v2"

	exploremodel "github.com/sunibgram/domain/model/explore"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	threaddto "github.com/sunibgram/webapi/dto/thread"
)

func (c *ThreadController) Mention(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	query := strings.TrimSpace(ctx.Query("q"))
	query = strings.TrimPrefix(query, "@")

	_, limit := ctrlshared.ParsePagination(ctx)
	users, err := c.threadService.GetMentionUsers(ctx.UserContext(), claims.UserID, query, limit)
	if err != nil {
		return ctx.Status(fiber.StatusInternalServerError).JSON(authdto.ErrorResponse{Message: "internal server error"})
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"data": c.toMentionUserResponses(users)})
}

func (c *ThreadController) toMentionUserResponses(users []exploremodel.ExploreUserResult) []threaddto.MentionUserResponse {
	responses := make([]threaddto.MentionUserResponse, len(users))
	for i, user := range users {
		avatarURL := ctrlshared.BuildMediaURL(user.AvatarObjectName, c.profileService.GetURL)

		responses[i] = threaddto.MentionUserResponse{
			UserID:      strconv.FormatUint(uint64(user.UserID), 10),
			Username:    user.Username,
			Name:        user.Name,
			UserProfile: avatarURL,
			IsFollowing: user.IsFollowing,
		}
	}
	return responses
}
