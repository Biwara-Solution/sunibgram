package authsvciface

import (
	"context"
	"errors"
	"mime/multipart"
	"time"

	usermodel "github.com/sunibgram/domain/model/user"
	userprofilemodel "github.com/sunibgram/domain/model/user_profile"
)

var (
	ErrWrongLogin         = errors.New("invalid email or password")
	ErrAccountClosed      = errors.New("this account was closed by an admin")
	ErrSessionRevoked     = errors.New("session expired or revoked")
	ErrSessionTransient   = errors.New("session lookup temporarily unavailable")
	ErrRefreshRateLimited = errors.New("refresh rate limit exceeded")
)

// RegisterInput bundles everything a single atomic registration needs. Media is
// uploaded and all rows (user, profile, settings, faculty) are persisted as one
// unit so a partial failure never leaves an orphaned account behind.
type RegisterInput struct {
	User              *usermodel.User
	Profile           *userprofilemodel.UserProfile
	ConfirmPassword   string
	Code              string // from the email, already verified
	Avatar            *multipart.FileHeader
	Banner            *multipart.FileHeader
	Bio               string
	FacultyID         *uint
	FacultyLocationID *uint
}

// LoginMeta carries request context for the post-login security-alert email:
// the device + IP shown to the user in the notification.
type LoginMeta struct {
	UserAgent string
	IP        string
}

type IAuthService interface {
	// Register creates the account and signs it in.
	Register(ctx context.Context, input RegisterInput) (usermodel.TokenPair, error)
	IsUsernameAvailable(username string) (bool, error)
	Login(email, password string, meta LoginMeta) (usermodel.TokenPair, error)
	RefreshToken(ctx context.Context, sid string) (usermodel.TokenPair, error)
	Logout(ctx context.Context, sid string) error
	// ChangePassword signs out every other device. The one with session keepSID stays.
	ChangePassword(userID uint, email, newPassword, keepSID string) error
	ForgotPassword(email, code, newPassword string) error
	// RequestDeletion hides the account at once and signs it out everywhere. It says when the account
	// is deleted for good. Until then a login keeps it.
	RequestDeletion(ctx context.Context, email, password string) (time.Time, error)
	// CloseAccount is for an admin: it hides the account, signs it out and keeps its owner out until
	// ReopenAccount. The owner gets the reason by email.
	CloseAccount(ctx context.Context, adminID, userID uint, reason string) error
	ReopenAccount(userID uint) error
	// DeleteDueAccounts deletes the accounts whose time has passed, with their files.
	DeleteDueAccounts(ctx context.Context) error
}
