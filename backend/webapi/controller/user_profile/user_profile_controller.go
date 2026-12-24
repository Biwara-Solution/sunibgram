package userprofilectrl

import (
	"strconv"
	"time"

	"github.com/gofiber/fiber/v2"

	chatroomsvciface "github.com/sunibgram/domain/service/chat_room"
	facultysvciface "github.com/sunibgram/domain/service/faculty"
	sockethubsvciface "github.com/sunibgram/domain/service/socket_hub"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	utils "github.com/sunibgram/webapi/dto/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	facultydto "github.com/sunibgram/webapi/dto/faculty"
	threaddto "github.com/sunibgram/webapi/dto/thread"
	userprofiledto "github.com/sunibgram/webapi/dto/user_profile"
)

type UserProfileController struct {
	profileService  userprofilesvciface.IUserProfileService
	facultyService  facultysvciface.IFacultyService
	hub             sockethubsvciface.IHub
	chatRoomService chatroomsvciface.IChatRoomService
}

func NewUserProfileController(
	profileService userprofilesvciface.IUserProfileService,
	facultyService facultysvciface.IFacultyService,
	hub sockethubsvciface.IHub,
	chatRoomService chatroomsvciface.IChatRoomService,
) *UserProfileController {
	return &UserProfileController{
		profileService:  profileService,
		facultyService:  facultyService,
		hub:             hub,
		chatRoomService: chatRoomService,
	}
}

func (c *UserProfileController) GetMyFaculty(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	uf, err := c.facultyService.GetUserFaculty(claims.UserID)
	if err != nil {
		return ctx.Status(fiber.StatusNotFound).JSON(authdto.ErrorResponse{Message: "faculty not found"})
	}
	return ctx.Status(fiber.StatusOK).JSON(facultydto.MyFacultyResponse{
		FacultyID:   uf.Faculty.FacultyID,
		FacultyName: uf.Faculty.FacultyName,
	})
}

func (c *UserProfileController) GetMyProfile(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	uid := claims.UserID
	return c.fetchAndRespond(ctx, uid, &uid)
}

// CompleteOnboarding clears the first-time follow-5 gate for the current user.
// Server validates the follow count, so a tampered client cannot skip it.
func (c *UserProfileController) CompleteOnboarding(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	if err := c.profileService.CompleteOnboarding(claims.UserID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "onboarding completed successfully"})
}

// GetOnboardingStatus reports the dynamic follow requirement (capped at the
// followable pool) and the caller's current following count, so the frontend
// gate can size itself and allow skipping when the app has no one to follow.
func (c *UserProfileController) GetOnboardingStatus(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	required, following, err := c.profileService.OnboardingStatus(claims.UserID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(userprofiledto.OnboardingStatusResponse{
		RequiredFollows: required,
		FollowingCount:  following,
	})
}

func (c *UserProfileController) GetProfile(ctx *fiber.Ctx) error {
	id, ok := ctrlshared.ParseIDParam(ctx, "id", "user")
	if !ok {
		return nil
	}
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	return c.fetchAndRespond(ctx, id, &claims.UserID)
}

// GetUsernameHistory returns the user's username-change log for the
// "about this account" page.
func (c *UserProfileController) GetUsernameHistory(ctx *fiber.Ctx) error {
	id, ok := ctrlshared.ParseIDParam(ctx, "id", "user")
	if !ok {
		return nil
	}
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	changes, err := c.profileService.UsernameHistory(claims.UserID, id)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	items := make([]userprofiledto.UsernameChangeItem, 0, len(changes))
	for _, ch := range changes {
		items = append(items, userprofiledto.UsernameChangeItem{
			OldUsername: ch.OldValue,
			NewUsername: ch.NewValue,
			ChangedAt:   utils.Wrap(ch.ChangedAt),
		})
	}
	return ctx.Status(fiber.StatusOK).JSON(userprofiledto.UsernameHistoryResponse{
		Count:   len(items),
		Changes: items,
	})
}

func (c *UserProfileController) UpdateProfile(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	var facultyID *uint
	if raw := ctx.FormValue("faculty_id"); raw != "" {
		fid, err := strconv.ParseUint(raw, 10, 64)
		if err != nil {
			return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid faculty_id"})
		}
		v := uint(fid)
		if _, err := c.facultyService.GetByID(v); err != nil {
			return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "faculty not found"})
		}
		facultyID = &v
	}

	input := userprofilesvciface.UpdateProfileInput{}

	if name := ctx.FormValue("name"); name != "" {
		input.Name = &name
	}
	if username := ctx.FormValue("username"); username != "" {
		input.Username = &username
	}
	avatarFile, _ := ctx.FormFile("avatar")
	bannerFile, _ := ctx.FormFile("banner")
	clearAvatar := ctx.FormValue("clear_avatar") == "true"
	clearBanner := ctx.FormValue("clear_banner") == "true"
	if avatarFile != nil && clearAvatar {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "cannot upload avatar and clear_avatar simultaneously"})
	}
	if bannerFile != nil && clearBanner {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "cannot upload banner and clear_banner simultaneously"})
	}
	if avatarFile != nil {
		input.Avatar = avatarFile
	} else if clearAvatar {
		input.ClearAvatar = true
	}
	if bannerFile != nil {
		input.Banner = bannerFile
	} else if clearBanner {
		input.ClearBanner = true
	}
	// An empty bio clears it, so what counts is that the field was sent.
	if form, err := ctx.MultipartForm(); err == nil && len(form.Value["bio"]) > 0 {
		input.Bio = &form.Value["bio"][0]
	}
	if raw := ctx.FormValue("faculty_location_id"); raw != "" {
		lid, err := strconv.ParseUint(raw, 10, 64)
		if err != nil {
			return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid faculty_location_id"})
		}
		v := uint(lid)
		input.FacultyLocationID = &v
	}
	if ctx.FormValue("clear_birthday") == "true" {
		input.BirthdayDate = &time.Time{}
	} else if raw := ctx.FormValue("birthday_date"); raw != "" {
		birthdayDate, err := ctrlshared.ParseDateField(raw, "birthday_date")
		if err != nil {
			return ctrlshared.HandleServiceError(ctx, err)
		}
		input.BirthdayDate = &birthdayDate
	}

	avatarChanged := input.Avatar != nil || input.ClearAvatar

	if err := c.profileService.UpdateProfile(ctx.UserContext(), claims.UserID, input); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	if facultyID != nil {
		if err := c.facultyService.SetUserFaculty(claims.UserID, facultyID); err != nil {
			return ctrlshared.HandleServiceError(ctx, err)
		}
	}

	// People with an open chat see the new photo at once.
	if avatarChanged && c.hub != nil && c.chatRoomService != nil {
		go func(userID uint) {
			defer func() { _ = recover() }()
			fp, err := c.profileService.GetProfile(userID, nil)
			if err != nil {
				return
			}
			avatarURL := ""
			if fp.Profile != nil {
				avatarURL = ctrlshared.BuildMediaURL(fp.Profile.AvatarObjectName, c.profileService.GetURL)
			}
			payload := fiber.Map{"user_id": userID, "avatar_url": avatarURL}
			partners, _ := c.chatRoomService.PrivatePartnerIDs(userID)
			c.hub.Send(append(partners, userID), "user:profile_updated", payload)
		}(claims.UserID)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "profile updated successfully"})
}

func (c *UserProfileController) fetchAndRespond(ctx *fiber.Ctx, userID uint, viewerID *uint) error {
	fp, err := c.profileService.GetProfile(userID, viewerID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	includeEmail := viewerID != nil && *viewerID == userID
	return ctx.Status(fiber.StatusOK).JSON(ToUserProfileResponse(fp, c.profileService.GetURL, includeEmail))
}

func ToUserProfileResponse(fp *userprofilesvciface.FullProfile, getURL func(string) string, includeEmail bool) userprofiledto.UserProfileResponse {
	// The viewer blocked them: strip to a shell. Keep only
	// identity + block flag so the client can render the restricted state.
	// Self-view is never blocked against itself, so includeEmail callers are safe.
	if fp.IsBlocked {
		shellAvatar := ""
		if fp.Profile != nil {
			shellAvatar = ctrlshared.BuildMediaURL(fp.Profile.AvatarObjectName, getURL)
		}
		return userprofiledto.UserProfileResponse{
			UserID:    fp.User.UserID,
			Name:      fp.User.Name,
			Username:  fp.User.UserName,
			AvatarURL: shellAvatar,
			IsBlocked: true,
		}
	}

	avatarURL := ""
	bannerURL := ""
	if fp.Profile != nil {
		avatarURL = ctrlshared.BuildMediaURL(fp.Profile.AvatarObjectName, getURL)
		bannerURL = ctrlshared.BuildMediaURL(fp.Profile.BannerObjectName, getURL)
	}
	bio := ""
	gender := ""
	birthdayDate := ""
	if fp.Profile != nil {
		bio = fp.Profile.Bio
		if includeEmail { // private, like the email address
			gender = string(fp.Profile.Gender)
			birthdayDate = ctrlshared.FormatDate(fp.Profile.BirthdayDate)
		}
	}
	followerCount := 0
	followingCount := 0
	if fp.Stat != nil {
		followerCount = fp.Stat.FollowerCount
		followingCount = fp.Stat.FollowingCount
	}
	var faculty *threaddto.FeedAuthorFaculty
	if fp.UserFaculty != nil {
		faculty = &threaddto.FeedAuthorFaculty{
			FacultyID:   fp.UserFaculty.FacultyID,
			FacultyName: fp.UserFaculty.Faculty.FacultyName,
		}
	}
	var facultyLocation *userprofiledto.FacultyLocationMini
	if fp.Profile != nil && fp.Profile.FacultyLocation != nil {
		facultyLocation = &userprofiledto.FacultyLocationMini{
			ID:     fp.Profile.FacultyLocation.ID,
			Name:   fp.Profile.FacultyLocation.Name,
			Region: fp.Profile.FacultyLocation.Region,
		}
	}
	email := ""
	// Self-view only: surface the per-field change cooldown (pre-computed by the
	// service) so the edit UI can disable the field and show the next-allowed date.
	var nameChangeAvailableAt, usernameChangeAvailableAt, facultyLocationChangeAvailableAt *utils.FormattedTime
	if includeEmail {
		email = fp.User.Email
		if fp.NameChangeAvailableAt != nil {
			w := utils.Wrap(*fp.NameChangeAvailableAt)
			nameChangeAvailableAt = &w
		}
		if fp.UsernameChangeAvailableAt != nil {
			w := utils.Wrap(*fp.UsernameChangeAvailableAt)
			usernameChangeAvailableAt = &w
		}
		if fp.FacultyLocationChangeAvailableAt != nil {
			w := utils.Wrap(*fp.FacultyLocationChangeAvailableAt)
			facultyLocationChangeAvailableAt = &w
		}
	}
	return userprofiledto.UserProfileResponse{
		UserID:         fp.User.UserID,
		Name:           fp.User.Name,
		Username:       fp.User.UserName,
		Email:          email,
		Gender:         gender,
		BirthdayDate:   birthdayDate,
		Bio:            bio,
		AvatarURL:      avatarURL,
		BannerURL:      bannerURL,
		FollowerCount:  followerCount,
		FollowingCount: followingCount,
		IsFollowing:    fp.IsFollowing,
		IsBlocked:      fp.IsBlocked,
		FollowsYou:     fp.FollowsYou,
		FollowedBy:     fp.FollowedBy,
		IsPrivate:      fp.IsPrivate,
		IsMuted:        fp.IsMuted,
		// Only meaningful on self-view; the frontend gate reads it off /profile/me.
		OnboardingCompleted:              includeEmail && fp.User.OnboardingCompleted,
		Faculty:                          faculty,
		FacultyLocation:                  facultyLocation,
		CreatedAt:                        utils.Wrap(fp.User.CreatedAt),
		NameChangeAvailableAt:            nameChangeAvailableAt,
		UsernameChangeAvailableAt:        usernameChangeAvailableAt,
		FacultyLocationChangeAvailableAt: facultyLocationChangeAvailableAt,
	}
}
