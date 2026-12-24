package ownfeedctrl

import (
	"github.com/gofiber/fiber/v2"

	ownfeedmodel "github.com/sunibgram/domain/model/own_feed"
	ownfeedsvciface "github.com/sunibgram/domain/service/own_feed"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	ownfeeddto "github.com/sunibgram/webapi/dto/own_feed"
)

type OwnFeedController struct {
	feeds    ownfeedsvciface.IOwnFeedService
	profiles userprofilesvciface.IUserProfileService
	posts    ctrlshared.Posts
}

func NewOwnFeedController(feeds ownfeedsvciface.IOwnFeedService, profiles userprofilesvciface.IUserProfileService, posts ctrlshared.Posts) *OwnFeedController {
	return &OwnFeedController{feeds: feeds, profiles: profiles, posts: posts}
}

func (c *OwnFeedController) Create(ctx *fiber.Ctx) error {
	return c.save(ctx, 0)
}

func (c *OwnFeedController) Update(ctx *fiber.Ctx) error {
	feedID, ok := ctrlshared.ParseIDParam(ctx, "id", "feed")
	if !ok {
		return nil
	}
	return c.save(ctx, feedID)
}

func (c *OwnFeedController) save(ctx *fiber.Ctx, feedID uint) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	var req ownfeeddto.SaveFeedRequest
	if err := ctx.BodyParser(&req); err != nil {
		return badBody(ctx)
	}
	feed := &ownfeedmodel.Feed{
		FeedID: feedID, UserID: claims.UserID, Name: req.Name, Topics: req.Topics, PeopleIDs: req.People, IsPublic: req.IsPublic,
	}
	if err := c.feeds.Save(feed); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"id": feed.FeedID})
}

func (c *OwnFeedController) List(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	feeds, order, err := c.feeds.List(claims.UserID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	data := make([]ownfeeddto.FeedResponse, len(feeds))
	for i := range feeds {
		data[i] = ownfeeddto.ToFeedResponse(&feeds[i])
	}
	return ctx.JSON(ownfeeddto.FeedListResponse{Data: data, Order: order})
}

func (c *OwnFeedController) SetOrder(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	var req ownfeeddto.FeedOrderRequest
	if err := ctx.BodyParser(&req); err != nil || req.Order == nil {
		return badBody(ctx)
	}
	if err := c.feeds.SetOrder(claims.UserID, req.Order); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"message": "order saved successfully"})
}

func (c *OwnFeedController) Get(ctx *fiber.Ctx) error {
	return c.onFeed(ctx, func(viewerID, feedID uint) error {
		feed, users, err := c.feeds.Get(viewerID, feedID)
		if err != nil {
			return ctrlshared.HandleServiceError(ctx, err)
		}
		open := ownfeeddto.OpenFeedResponse{FeedResponse: ownfeeddto.ToFeedResponse(feed), PeopleCount: len(feed.PeopleIDs)}
		if open.People, err = ctrlshared.People(c.profiles, users); err != nil {
			return ctrlshared.HandleServiceError(ctx, err)
		}
		return ctx.JSON(open)
	})
}

func (c *OwnFeedController) Delete(ctx *fiber.Ctx) error {
	return c.onFeed(ctx, func(viewerID, feedID uint) error {
		return done(ctx, c.feeds.Delete(viewerID, feedID), "feed deleted successfully")
	})
}

func (c *OwnFeedController) Add(ctx *fiber.Ctx) error {
	return c.onFeed(ctx, func(viewerID, feedID uint) error {
		return done(ctx, c.feeds.SetAdded(viewerID, feedID, true), "feed added successfully")
	})
}

func (c *OwnFeedController) Remove(ctx *fiber.Ctx) error {
	return c.onFeed(ctx, func(viewerID, feedID uint) error {
		return done(ctx, c.feeds.SetAdded(viewerID, feedID, false), "feed removed successfully")
	})
}

func (c *OwnFeedController) Posts(ctx *fiber.Ctx) error {
	return c.onFeed(ctx, func(viewerID, feedID uint) error {
		cursor, limit := ctrlshared.ParseCursor(ctx)
		page, err := c.feeds.Posts(ctx.UserContext(), viewerID, feedID, cursor, limit)
		return c.posts.SendPage(ctx, viewerID, page, err)
	})
}

func (c *OwnFeedController) onFeed(ctx *fiber.Ctx, do func(viewerID, feedID uint) error) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	feedID, ok := ctrlshared.ParseIDParam(ctx, "id", "feed")
	if !ok {
		return nil
	}
	return do(claims.UserID, feedID)
}

func badBody(ctx *fiber.Ctx) error {
	return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
}

func done(ctx *fiber.Ctx, err error, message string) error {
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"message": message})
}
