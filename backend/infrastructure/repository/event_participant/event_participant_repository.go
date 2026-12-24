package eventparticipantrepo

import (
	"gorm.io/gorm"

	threadmodel "github.com/sunibgram/domain/model/thread"
	eventparticipantrepoiface "github.com/sunibgram/domain/repository/event_participant"
)

type EventParticipantRepository struct {
	writeDB *gorm.DB
}

func NewEventParticipantRepository(writeDB *gorm.DB) eventparticipantrepoiface.IEventParticipantRepository {
	return &EventParticipantRepository{writeDB: writeDB}
}

func (r *EventParticipantRepository) Join(userID uint, eventID string) error {
	return r.change(eventID, 1, "INSERT INTO event_participants (user_id, event_id) VALUES (?, ?) ON CONFLICT DO NOTHING", userID, eventID)
}

func (r *EventParticipantRepository) Leave(userID uint, eventID string) error {
	return r.change(eventID, -1, "DELETE FROM event_participants WHERE user_id = ? AND event_id = ?", userID, eventID)
}

func (r *EventParticipantRepository) change(eventID string, by int, statement string, args ...any) error {
	return r.writeDB.Transaction(func(tx *gorm.DB) error {
		res := tx.Exec(statement, args...)
		if res.Error != nil || res.RowsAffected == 0 {
			return res.Error
		}
		return tx.Model(&threadmodel.Event{}).Where("id = ?", eventID).
			UpdateColumn("participant_count", gorm.Expr("GREATEST(participant_count + ?, 0)", by)).Error
	})
}
