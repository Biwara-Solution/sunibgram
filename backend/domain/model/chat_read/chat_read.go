package chatreadmodel

import (
	"time"

	chatmodel "github.com/sunibgram/domain/model/chat"
)

type ChatRead struct {
	ReadID uint           `gorm:"primaryKey;autoIncrement"`
	ChatID uint           `gorm:"not null"`
	Chat   chatmodel.Chat `gorm:"foreignKey:ChatID;references:ChatID;constraint:OnUpdate:NO ACTION,OnDelete:CASCADE"`
	UserID uint           `gorm:"not null"`
	ReadAt time.Time
}

func (ChatRead) TableName() string {
	return "chat_reads"
}
