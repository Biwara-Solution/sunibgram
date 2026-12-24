package usersettingsmodel

import (
	"errors"
	"strings"

	usermodel "github.com/sunibgram/domain/model/user"
)

type UserTheme string

const (
	UserThemeBlack UserTheme = "black"
	UserThemeWhite UserTheme = "white"
	// UserThemeSystem follows the device.
	UserThemeSystem UserTheme = "system"
)

type UserSettings struct {
	UserID    uint           `gorm:"primaryKey;autoIncrement:false"`
	User      usermodel.User `gorm:"foreignKey:UserID;references:UserID;constraint:OnUpdate:NO ACTION,OnDelete:CASCADE"`
	IsPrivate bool           `gorm:"not null;default:false"`
	UserTheme UserTheme      `gorm:"type:varchar(20);not null;default:'system'"`
	// LikeNotices is off when likes must not show in Activity.
	LikeNotices bool `gorm:"not null;default:true"`
	// ArchiveAfterDays is the age at which posts go to the archive by themselves. 0 is off.
	ArchiveAfterDays int `gorm:"not null;default:0"`
}

func (UserSettings) TableName() string {
	return "user_settings"
}

func ValidateArchiveAfter(days int) error {
	switch days {
	case 0, 30, 90, 365:
		return nil
	}
	return errors.New("days must be one of: 0, 30, 90, 365")
}

// ParseUserTheme normalizes raw input (lowercase, trimmed) to a UserTheme.
func ParseUserTheme(raw string) UserTheme {
	return UserTheme(strings.ToLower(strings.TrimSpace(raw)))
}

// ValidateUserTheme reports whether t is an allowed theme value.
func ValidateUserTheme(t UserTheme) error {
	switch t {
	case UserThemeBlack, UserThemeWhite, UserThemeSystem:
		return nil
	default:
		return errors.New("user_theme must be one of: black, white, system")
	}
}
