package eventparticipantrepoiface

type IEventParticipantRepository interface {
	// Join and Leave change nothing when there is nothing to change.
	Join(userID uint, eventID string) error
	Leave(userID uint, eventID string) error
}
