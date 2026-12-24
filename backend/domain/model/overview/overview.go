package overviewmodel

// Overview is what an admin sees first: what waits for an answer, and how big the app is.
type Overview struct {
	OpenReports    int
	PendingEvents  int
	OpenFeedback   int
	Accounts       int
	Communities    int
	UpcomingEvents int
}
