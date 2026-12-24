package eventparticipantsvciface

import "context"

type IEventParticipantService interface {
	Join(ctx context.Context, userID uint, eventID string) error
	Leave(userID uint, eventID string) error
}
