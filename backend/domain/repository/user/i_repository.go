package userrepoiface

import (
	"context"
	"time"

	exploremodel "github.com/sunibgram/domain/model/explore"
	usermodel "github.com/sunibgram/domain/model/user"
	userprofilemodel "github.com/sunibgram/domain/model/user_profile"
	usersettingsmodel "github.com/sunibgram/domain/model/user_settings"
)

type IUserRepository interface {
	Save(user *usermodel.User) error
	// RegisterAccount atomically creates user + profile + settings + (optional)
	// faculty assignment in a single transaction. Returns a friendly
	// "email already registered" / "username already taken" on unique violation.
	RegisterAccount(user *usermodel.User, profile *userprofilemodel.UserProfile, settings *usersettingsmodel.UserSettings, facultyID *uint) error
	FindByID(id uint) (*usermodel.User, error)
	FindByIDs(ids []uint) ([]usermodel.User, error)
	FindByEmail(email string) (*usermodel.User, error)
	FindByUserName(username string) (*usermodel.User, error)
	ExistsByEmail(email string) (bool, error)
	ExistsByUserName(username string) (bool, error)
	// FindForAdmin finds accounts by a part of the name, username or email, the newest first. Closed ones too.
	FindForAdmin(query, role string, page, limit int) ([]usermodel.User, int64, error)
	// CountActivity counts what an account posted and how often it was reported.
	CountActivity(userID uint) (posts, reports int, err error)
	UpdatePassword(userID uint, hashedPassword string) error
	UpdateInfo(userID uint, name, username string) error
	IsOnboarded(userID uint) (bool, error)
	CompleteOnboarding(userID uint) error
	// CountFollowablePeers counts non-admin users excluding the given user — the
	// pool of people a first-time user can follow to clear the onboarding gate.
	CountFollowablePeers(excludeUserID uint) (int64, error)
	// StartDeletion hides the account until it is deleted at the given time. Communities without another
	// admin get one, and events that other people joined are cancelled. It returns the ids of those events.
	// signOut runs when nothing speaks against it any more. When it fails, nothing changes.
	StartDeletion(userID uint, at time.Time, signOut func() error) (cancelled []string, err error)
	// CloseAccount hides the account like StartDeletion, but it stays until an admin opens it again.
	CloseAccount(userID, adminID uint, reason string, signOut func() error) (cancelled []string, err error)
	ReopenAccount(userID uint) error
	// KeepAccount takes the deletion back. It reports false when the time has passed.
	KeepAccount(userID uint) (bool, error)
	// DueForDeletion lists accounts whose time has passed.
	DueForDeletion(ctx context.Context) ([]usermodel.User, error)
	// StoredFiles names every file that DeleteAccount leaves without an owner.
	StoredFiles(ctx context.Context, userID uint) ([]string, error)
	// DeleteAccount deletes a due account with everything it has, and corrects the numbers of others.
	DeleteAccount(ctx context.Context, userID uint) error
	SearchForShare(ctx context.Context, query string, excludeUserID uint) ([]exploremodel.ExploreUserResult, error)
}
