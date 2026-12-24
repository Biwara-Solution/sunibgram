package usersettingsuc

import (
	"context"
	"errors"

	"gorm.io/gorm"

	usersettingsmodel "github.com/sunibgram/domain/model/user_settings"
	followrepoiface "github.com/sunibgram/domain/repository/follow"
	usersettingsrepoiface "github.com/sunibgram/domain/repository/user_settings"
	followsvciface "github.com/sunibgram/domain/service/follow"
	usersettingssvciface "github.com/sunibgram/domain/service/user_settings"
)

type UserSettingsService struct {
	settingsRepo usersettingsrepoiface.IUserSettingsRepository
	follows      followsvciface.IFollowService
	followRepo   followrepoiface.IFollowRepository
}

func NewUserSettingsService(settingsRepo usersettingsrepoiface.IUserSettingsRepository, follows followsvciface.IFollowService, followRepo followrepoiface.IFollowRepository) usersettingssvciface.IUserSettingsService {
	return &UserSettingsService{settingsRepo: settingsRepo, follows: follows, followRepo: followRepo}
}

func (s *UserSettingsService) GetUserSettingByUserID(ctx context.Context, userID uint) (*usersettingsmodel.UserSettings, error) {
	setting, err := s.settingsRepo.GetUserSettingByUserID(ctx, userID)
	if errors.Is(err, gorm.ErrRecordNotFound) {
		return nil, errors.New("user settings not found")
	}
	return setting, err
}

func (s *UserSettingsService) UpdateUserSetting(ctx context.Context, userID uint, isPrivate bool) error {
	existing, err := s.settingsRepo.GetUserSettingByUserID(ctx, userID)
	if err != nil && !errors.Is(err, gorm.ErrRecordNotFound) {
		return err
	}
	if existing != nil && existing.UserID != userID {
		return errors.New("only the owner can update this setting")
	}
	if err := s.settingsRepo.UpdateUserSetting(ctx, &usersettingsmodel.UserSettings{
		UserID:    userID,
		IsPrivate: isPrivate,
	}); err != nil || isPrivate {
		return err
	}
	// A public account has nobody to accept, so everyone who waited follows it now.
	waiting, err := s.followRepo.RequesterIDs(userID)
	for _, id := range waiting {
		if err := s.follows.AcceptRequest(userID, id); err != nil && err.Error() != "request not found" {
			return err
		}
	}
	return err
}

func (s *UserSettingsService) UpdateUserTheme(ctx context.Context, userID uint, theme string) error {
	parsed := usersettingsmodel.ParseUserTheme(theme)
	if err := usersettingsmodel.ValidateUserTheme(parsed); err != nil {
		return err
	}
	return s.settingsRepo.UpdateUserTheme(ctx, &usersettingsmodel.UserSettings{
		UserID:    userID,
		UserTheme: parsed,
	})
}

func (s *UserSettingsService) SetLikeNotices(ctx context.Context, userID uint, on bool) error {
	return s.settingsRepo.SetLikeNotices(ctx, userID, on)
}
