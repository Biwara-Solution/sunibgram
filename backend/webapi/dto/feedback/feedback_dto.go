package feedbackdto

import utils "github.com/sunibgram/webapi/dto/_shared"

type UpdateStatusRequest struct {
	Status string `json:"status"`
}

type FeedbackAuthor struct {
	UserID     uint   `json:"user_id"`
	Username   string `json:"username"`
	Name       string `json:"name"`
	UserAvatar string `json:"user_avatar"`
}

type FeedbackResponse struct {
	ID        string              `json:"id"`
	Type      string              `json:"type"`
	Body      string              `json:"body"`
	Status    string              `json:"status"`
	Images    []string            `json:"images"`
	Author    FeedbackAuthor      `json:"author"`
	CreatedAt utils.FormattedTime `json:"created_at"`
	UpdatedAt utils.FormattedTime `json:"updated_at"`
}

type FeedbackListMeta struct {
	Total int64 `json:"total"`
	Page  int   `json:"page"`
	Limit int   `json:"limit"`
}

type PaginatedFeedbackResponse struct {
	Data []FeedbackResponse `json:"data"`
	Meta FeedbackListMeta   `json:"meta"`
}

type CrashRequest struct {
	Message string `json:"message"`
	Stack   string `json:"stack"`
	Page    string `json:"page"`
}
