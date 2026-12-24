package reportdto

import (
	utils "github.com/sunibgram/webapi/dto/_shared"
	threaddto "github.com/sunibgram/webapi/dto/thread"
)

type CreateReportRequest struct {
	ReportedUserID *uint  `json:"reported_user_id"`
	ReportedPostID *uint  `json:"reported_post_id"`
	ViolationID    string `json:"violation_id"`
	Explanation    string `json:"explanation"`
}

type UpdateReportStatusRequest struct {
	Status string `json:"status"`
}

type PersonResponse struct {
	UserID    uint   `json:"user_id"`
	Username  string `json:"username"`
	AvatarURL string `json:"avatar_url,omitempty"`
}

type ReportResponse struct {
	ID     string `json:"id"`
	About  string `json:"about"` // person, post or reply
	Status string `json:"status"`
	Type   string `json:"type"`
	// Person is the reported account or the author of the post. It is missing when the account is gone.
	Person      *PersonResponse      `json:"person,omitempty"`
	PostID      *uint                `json:"post_id,omitempty"` // missing when the post is gone
	Text        string               `json:"text"`
	HasMedia    bool                 `json:"has_media"`
	Reporter    PersonResponse       `json:"reporter"`
	Explanation string               `json:"explanation"`
	CreatedAt   utils.FormattedTime  `json:"created_at"`
	ClosedBy    string               `json:"closed_by,omitempty"`
	ClosedAt    *utils.FormattedTime `json:"closed_at,omitempty"`
}

type ReportDetailResponse struct {
	ReportResponse
	Post         *threaddto.FeedItemResponse `json:"post,omitempty"`
	OtherReports int                         `json:"other_reports"`
	SamePost     int                         `json:"same_post"`
}

type PaginatedReportResponse struct {
	Data []ReportResponse   `json:"data"`
	Meta threaddto.FeedMeta `json:"meta"`
}
