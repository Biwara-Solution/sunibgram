package userprofilerepoiface

import userprofilemodel "github.com/sunibgram/domain/model/user_profile"

type IUserProfileRepository interface {
	// Update writes only the given columns, so two edits at once do not undo each other.
	Update(userID uint, fields map[string]any) error
	FindByUserID(userID uint) (*userprofilemodel.UserProfile, error)
	FindByUserIDs(ids []uint) ([]userprofilemodel.UserProfile, error)
	// UpdateFacultyLocation sets the user's home campus and invalidates the profile cache.
	UpdateFacultyLocation(userID uint, locationID *uint) error
}
