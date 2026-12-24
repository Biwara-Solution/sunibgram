package userdto

import (
	"time"

	utils "github.com/sunibgram/webapi/dto/_shared"
	threaddto "github.com/sunibgram/webapi/dto/thread"
	userprofiledto "github.com/sunibgram/webapi/dto/user_profile"
)

// UserFacultyMini is the faculty summary embedded in an admin user row.
type UserFacultyMini struct {
	FacultyID   uint   `json:"faculty_id"`
	FacultyName string `json:"faculty_name"`
}

type UserResponse struct {
	UserID    uint                `json:"user_id"`
	Name      string              `json:"name"`
	UserName  string              `json:"username"`
	Email     string              `json:"email"`
	RoleID    uint                `json:"role_id"`
	RoleName  string              `json:"role_name"`
	AvatarURL string              `json:"avatar_url,omitempty"`
	Faculty   *UserFacultyMini    `json:"faculty,omitempty"`
	CreatedAt utils.FormattedTime `json:"created_at"`
	// Set when an admin closed the account.
	ClosedAt     *time.Time `json:"closed_at,omitempty"`
	ClosedReason *string    `json:"closed_reason,omitempty"`
}

// AdminUserDetailResponse is the admin-only single-user view. It embeds the full
// profile response and adds the role fields the public profile DTO omits — this
// is why the admin user-detail modal was rendering an empty role.
type AdminUserDetailResponse struct {
	userprofiledto.UserProfileResponse
	RoleID      uint   `json:"role_id"`
	RoleName    string `json:"role_name"`
	PostCount   int    `json:"post_count"`
	ReportCount int    `json:"report_count"`
}

type PaginatedUsersResponse struct {
	Data []UserResponse     `json:"data"`
	Meta threaddto.FeedMeta `json:"meta"`
}
