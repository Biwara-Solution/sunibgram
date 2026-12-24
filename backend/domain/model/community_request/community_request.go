package communityrequestmodel

import "time"

// PendingRequest is one person who waits for an answer.
type PendingRequest struct {
	UserID           uint
	Username         string
	Name             string
	AvatarObjectName string
	FacultyName      string
	CreatedAt        time.Time
}
