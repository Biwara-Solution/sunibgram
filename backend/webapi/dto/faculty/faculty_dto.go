package facultydto

import (
	threaddto "github.com/sunibgram/webapi/dto/thread"
)

type CreateFacultyRequest struct {
	FacultyName string `json:"faculty_name"`
}

type UpdateFacultyRequest struct {
	FacultyName string `json:"faculty_name"`
}

type AssignUserFacultyRequest struct {
	UserID    uint `json:"user_id"`
	FacultyID uint `json:"faculty_id"`
}

type FacultyResponse struct {
	FacultyID   uint   `json:"faculty_id"`
	FacultyName string `json:"faculty_name"`
	// Only in the list for admins.
	StudentCount *int `json:"student_count,omitempty"`
}

type PaginatedFacultyResponse struct {
	Data []FacultyResponse  `json:"data"`
	Meta threaddto.FeedMeta `json:"meta"`
}

type MyFacultyResponse struct {
	FacultyID   uint   `json:"faculty_id"`
	FacultyName string `json:"faculty_name"`
}
