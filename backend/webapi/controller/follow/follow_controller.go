package followctrl

import (
	"github.com/gofiber/fiber/v2"

	usermodel "github.com/sunibgram/domain/model/user"
	followsvciface "github.com/sunibgram/domain/service/follow"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	followdto "github.com/sunibgram/webapi/dto/follow"
	threaddto "github.com/sunibgram/webapi/dto/thread"
)

type FollowController struct {
	followService  followsvciface.IFollowService
	profileService userprofilesvciface.IUserProfileService
}

func NewFollowController(followService followsvciface.IFollowService, profileService userprofilesvciface.IUserProfileService) *FollowController {
	return &FollowController{followService: followService, profileService: profileService}
}

func (c *FollowController) Follow(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	targetID, ok := ctrlshared.ParseIDParam(ctx, "id", "user")
	if !ok {
		return nil
	}
	requested, err := c.followService.Follow(claims.UserID, targetID)
	if err != nil {
		if err.Error() == "user not found" {
			return ctx.Status(fiber.StatusNotFound).JSON(authdto.ErrorResponse{Message: err.Error()})
		}
		if err.Error() == "blocked" {
			return ctx.Status(fiber.StatusForbidden).JSON(authdto.ErrorResponse{Message: err.Error()})
		}
		return ctx.Status(fiber.StatusConflict).JSON(authdto.ErrorResponse{Message: err.Error()})
	}
	message := "followed successfully"
	if requested {
		message = "requested successfully"
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": message, "requested": requested})
}

func (c *FollowController) Unfollow(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	targetID, ok := ctrlshared.ParseIDParam(ctx, "id", "user")
	if !ok {
		return nil
	}
	if err := c.followService.Unfollow(claims.UserID, targetID); err != nil {
		return ctx.Status(fiber.StatusNotFound).JSON(authdto.ErrorResponse{Message: err.Error()})
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "unfollowed successfully"})
}

func (c *FollowController) GetFollowing(ctx *fiber.Ctx) error {
	return c.sendPeople(ctx, "user_id", c.followService.GetFollowing)
}

func (c *FollowController) GetFollowers(ctx *fiber.Ctx) error {
	return c.sendPeople(ctx, "user_id", c.followService.GetFollowers)
}

func (c *FollowController) GetMyFollowing(ctx *fiber.Ctx) error {
	return c.sendPeople(ctx, "", c.followService.GetFollowing)
}

func (c *FollowController) GetMyFollowers(ctx *fiber.Ctx) error {
	return c.sendPeople(ctx, "", c.followService.GetFollowers)
}

func (c *FollowController) GetRequests(ctx *fiber.Ctx) error {
	return c.sendPeople(ctx, "", func(viewerID, _ uint, page, limit int) ([]usermodel.User, int64, error) {
		return c.followService.Requests(viewerID, page, limit)
	})
}

// GetRequested lists the private accounts that still have to answer, so every Follow button in
// the app can say so.
func (c *FollowController) GetRequested(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	ids, err := c.followService.RequestedIDs(claims.UserID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"user_ids": ids})
}

func (c *FollowController) AcceptRequest(ctx *fiber.Ctx) error {
	return c.answerRequest(ctx, c.followService.AcceptRequest, "request accepted successfully")
}

func (c *FollowController) DeclineRequest(ctx *fiber.Ctx) error {
	return c.answerRequest(ctx, c.followService.DeclineRequest, "request declined successfully")
}

func (c *FollowController) answerRequest(ctx *fiber.Ctx, answer func(targetID, requesterID uint) error, message string) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	requesterID, ok := ctrlshared.ParseIDParam(ctx, "id", "user")
	if !ok {
		return nil
	}
	if err := answer(claims.UserID, requesterID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"message": message})
}

// sendPeople answers with one page of people around the user named in the path, or around the
// viewer when param is empty.
func (c *FollowController) sendPeople(ctx *fiber.Ctx, param string, list func(viewerID, userID uint, page, limit int) ([]usermodel.User, int64, error)) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	userID := claims.UserID
	if param != "" {
		if userID, ok = ctrlshared.ParseIDParam(ctx, param, "user"); !ok {
			return nil
		}
	}
	page, limit := ctrlshared.ParsePagination(ctx)
	users, total, err := list(claims.UserID, userID, page, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	data, err := c.toFollowUserResponses(claims.UserID, users)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(followdto.PaginatedFollowUsersResponse{
		Data: data,
		Meta: threaddto.FeedMeta{Total: total, Page: page, Limit: limit},
	})
}

func (c *FollowController) toFollowUserResponses(viewerID uint, users []usermodel.User) ([]followdto.FollowUserResponse, error) {
	data := make([]followdto.FollowUserResponse, len(users))
	if len(users) == 0 {
		return data, nil
	}
	ids := make([]uint, len(users))
	for i, user := range users {
		ids[i] = user.UserID
	}
	profiles, err := c.profileService.GetProfiles(ids)
	if err != nil {
		return nil, err
	}
	faculties, err := c.profileService.GetUserFaculties(ids)
	if err != nil {
		return nil, err
	}
	following, followers, err := c.followService.Relations(viewerID, ids)
	if err != nil {
		return nil, err
	}
	avatars := make(map[uint]string, len(profiles))
	for _, profile := range profiles {
		avatars[profile.UserID] = ctrlshared.BuildMediaURL(profile.AvatarObjectName, c.profileService.GetURL)
	}
	facultyNames := make(map[uint]string, len(faculties))
	for _, faculty := range faculties {
		facultyNames[faculty.UserID] = faculty.Faculty.FacultyName
	}
	for i, user := range users {
		data[i] = followdto.FollowUserResponse{
			UserID:      user.UserID,
			Name:        user.Name,
			UserName:    user.UserName,
			AvatarURL:   avatars[user.UserID],
			FacultyName: facultyNames[user.UserID],
			IsFollowing: following[user.UserID],
			FollowsYou:  followers[user.UserID],
		}
	}
	return data, nil
}
