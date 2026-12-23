package eventpinmodel

import "time"

type UserEventPin struct {
	UserID    uint   `gorm:"primaryKey;autoIncrement:false"`
	EventID   string `gorm:"type:varchar(36);primaryKey"`
	CreatedAt time.Time
}
