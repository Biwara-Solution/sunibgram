package communityrulemodel

import (
	"time"

	communitymodel "github.com/sunibgram/domain/model/community"
)

type CommunityRule struct {
	ID          uint                     `gorm:"primaryKey;autoIncrement"`
	CommunityID uint                     `gorm:"not null"`
	Community   communitymodel.Community `gorm:"foreignKey:CommunityID;references:CommunityID;constraint:OnUpdate:NO ACTION,OnDelete:CASCADE"`
	OrderNum    int                      `gorm:"not null"`
	Text        string                   `gorm:"type:varchar(500);not null"`
	CreatedAt   time.Time
	UpdatedAt   time.Time
}
