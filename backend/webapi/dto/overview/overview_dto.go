package overviewdto

type OverviewResponse struct {
	OpenReports    int `json:"open_reports"`
	PendingEvents  int `json:"pending_events"`
	OpenFeedback   int `json:"open_feedback"`
	Accounts       int `json:"accounts"`
	Communities    int `json:"communities"`
	UpcomingEvents int `json:"upcoming_events"`
}
