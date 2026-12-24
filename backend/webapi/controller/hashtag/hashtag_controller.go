package hashtagctrl

import (
	"github.com/gofiber/fiber/v2"

	hashtagsvciface "github.com/sunibgram/domain/service/hashtag"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
)

type HashtagController struct {
	hashtagService hashtagsvciface.IHashtagService
}

func NewHashtagController(hashtagService hashtagsvciface.IHashtagService) *HashtagController {
	return &HashtagController{hashtagService: hashtagService}
}

// GetTopics answers {"days": 1 or 7, "data": [{"name", "posts", "faculty"}]}.
func (c *HashtagController) GetTopics(ctx *fiber.Ctx) error {
	topics, err := c.hashtagService.Topics(ctx.UserContext())
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(topics)
}
