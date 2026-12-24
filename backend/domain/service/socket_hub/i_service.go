package sockethubsvciface

// IHub delivers live events to people, whichever server they are connected to.
type IHub interface {
	// Connect adds an open connection. The channel is closed when the connection has to end:
	// its session was signed out, or it is too slow to keep up.
	Connect(userID uint, sessionID string) (messages <-chan []byte, disconnect func())
	Send(userIDs []uint, event string, payload any)
	// EndSessions closes the connections of signed-out sessions.
	EndSessions(sessionIDs ...string)
}
