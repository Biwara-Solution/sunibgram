package eventreviewdto

import utils "github.com/sunibgram/webapi/dto/_shared"

type ApproveEventRequest struct {
	Version int64 `json:"version"`
}

type DeclineEventRequest struct {
	Reason string `json:"reason" validate:"required"`
}

type RevisionRequest struct {
	Note string `json:"note" validate:"required"`
}

type EventAdminReviewNoteResponse struct {
	RevisionNumber int                 `json:"revision_number"`
	Notes          string              `json:"notes"`
	AdminName      string              `json:"admin_name"`
	CreatedAt      utils.FormattedTime `json:"created_at"`
}
