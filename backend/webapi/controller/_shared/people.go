package ctrlshared

import (
	"github.com/gofiber/fiber/v2"

	usermodel "github.com/sunibgram/domain/model/user"
	followsvciface "github.com/sunibgram/domain/service/follow"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	utils "github.com/sunibgram/webapi/dto/_shared"
	followdto "github.com/sunibgram/webapi/dto/follow"
)

// People adds the photo and the faculty to each user.
func People(profiles userprofilesvciface.IUserProfileService, users []usermodel.User) ([]utils.PersonResponse, error) {
	people := make([]utils.PersonResponse, len(users))
	if len(users) == 0 {
		return people, nil
	}
	ids := make([]uint, len(users))
	for i, user := range users {
		ids[i] = user.UserID
	}
	found, err := profiles.GetProfiles(ids)
	if err != nil {
		return nil, err
	}
	faculties, err := profiles.GetUserFaculties(ids)
	if err != nil {
		return nil, err
	}
	avatars := make(map[uint]string, len(found))
	for _, profile := range found {
		avatars[profile.UserID] = BuildMediaURL(profile.AvatarObjectName, profiles.GetURL)
	}
	facultyNames := make(map[uint]string, len(faculties))
	for _, faculty := range faculties {
		facultyNames[faculty.UserID] = faculty.Faculty.FacultyName
	}
	for i, user := range users {
		people[i] = utils.PersonResponse{
			UserID:      user.UserID,
			Name:        user.Name,
			UserName:    user.UserName,
			AvatarURL:   avatars[user.UserID],
			FacultyName: facultyNames[user.UserID],
		}
	}
	return people, nil
}

// PeopleWithFollow also says who follows whom, for a list with Follow buttons.
func PeopleWithFollow(profiles userprofilesvciface.IUserProfileService, follows followsvciface.IFollowService, viewerID uint, users []usermodel.User) ([]followdto.FollowUserResponse, error) {
	data := make([]followdto.FollowUserResponse, len(users))
	if len(users) == 0 {
		return data, nil
	}
	people, err := People(profiles, users)
	if err != nil {
		return nil, err
	}
	ids := make([]uint, len(users))
	for i, user := range users {
		ids[i] = user.UserID
	}
	following, followers, err := follows.Relations(viewerID, ids)
	if err != nil {
		return nil, err
	}
	for i, person := range people {
		data[i] = followdto.FollowUserResponse{
			PersonResponse: person,
			IsFollowing:    following[person.UserID],
			FollowsYou:     followers[person.UserID],
		}
	}
	return data, nil
}

// SendMyPeople answers with one page of the people that the viewer blocked or muted.
func SendMyPeople(ctx *fiber.Ctx, profiles userprofilesvciface.IUserProfileService, list func(userID uint, page, limit int) ([]usermodel.User, error)) error {
	claims, ok := RequireAuth(ctx)
	if !ok {
		return nil
	}
	page, limit := ParsePageCursor(ctx)
	users, err := list(claims.UserID, page, limit)
	if err != nil {
		return HandleServiceError(ctx, err)
	}
	people, err := People(profiles, users)
	if err != nil {
		return HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"data": people, "meta": NextPage(page, limit, len(people))})
}
