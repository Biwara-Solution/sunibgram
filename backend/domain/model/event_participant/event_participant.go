package eventparticipantmodel

import "time"

type EventParticipant struct {
	UserID   uint   `gorm:"primaryKey;autoIncrement:false"`
	EventID  string `gorm:"type:varchar(36);primaryKey"`
	JoinedAt time.Time
}
