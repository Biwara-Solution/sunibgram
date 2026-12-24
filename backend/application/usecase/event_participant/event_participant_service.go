package eventparticipantuc

import (
	"context"
	"errors"

	threadmodel "github.com/sunibgram/domain/model/thread"
	eventrepoiface "github.com/sunibgram/domain/repository/event"
	eventparticipantrepoiface "github.com/sunibgram/domain/repository/event_participant"
	eventparticipantsvciface "github.com/sunibgram/domain/service/event_participant"
)

type EventParticipantService struct {
	partRepo  eventparticipantrepoiface.IEventParticipantRepository
	eventRepo eventrepoiface.IEventRepository
}

func NewEventParticipantService(partRepo eventparticipantrepoiface.IEventParticipantRepository, eventRepo eventrepoiface.IEventRepository) eventparticipantsvciface.IEventParticipantService {
	return &EventParticipantService{partRepo: partRepo, eventRepo: eventRepo}
}

func (s *EventParticipantService) Join(ctx context.Context, userID uint, eventID string) error {
	event, err := s.eventRepo.Find(ctx, eventID, userID, false)
	if err != nil {
		return err
	}
	if event.Status != threadmodel.EventApproved {
		return errors.New("event is not open")
	}
	if event.IsOver() {
		return errors.New("event has already ended")
	}
	return s.partRepo.Join(userID, eventID)
}

func (s *EventParticipantService) Leave(userID uint, eventID string) error {
	return s.partRepo.Leave(userID, eventID)
}
