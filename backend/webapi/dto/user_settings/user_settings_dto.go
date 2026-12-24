package usersettingsdto

type UserSettingsResponse struct {
	UserID      uint   `json:"user_id"`
	IsPrivate   bool   `json:"is_private"`
	UserTheme   string `json:"user_theme"`
	LikeNotices bool   `json:"like_notices"`
	// ArchiveAfterDays is 0 when old posts stay.
	ArchiveAfterDays int `json:"archive_after_days"`
}

type UpdateUserSettingsRequest struct {
	IsPrivate bool `json:"is_private"`
}

type UpdateUserThemeRequest struct {
	UserTheme string `json:"user_theme"`
}

type UpdateLikeNoticesRequest struct {
	On bool `json:"on"`
}
