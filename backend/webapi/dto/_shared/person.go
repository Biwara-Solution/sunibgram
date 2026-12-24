package utils

// PersonResponse is someone in a list of people.
type PersonResponse struct {
	UserID      uint   `json:"user_id"`
	Name        string `json:"name"`
	UserName    string `json:"username"`
	AvatarURL   string `json:"avatar_url"`
	FacultyName string `json:"faculty_name,omitempty"`
}
