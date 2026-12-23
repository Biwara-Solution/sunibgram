package communitymodel

import (
	"time"

	"github.com/google/uuid"

	categorymodel "github.com/sunibgram/domain/model/category"
	communitydiscovermodel "github.com/sunibgram/domain/model/community_discover"
	usermodel "github.com/sunibgram/domain/model/user"
)

type CommunityVisibility string

const (
	CommunityVisibilityPublic  CommunityVisibility = "PUBLIC"
	CommunityVisibilityPrivate CommunityVisibility = "PRIVATE"
)

type Community struct {
	CommunityID      uint                                             `gorm:"primaryKey;autoIncrement"`
	UserID           uint                                             `gorm:"not null"`
	User             usermodel.User                                   `gorm:"foreignKey:UserID;references:UserID"`
	Name             string                                           `gorm:"type:varchar(100);not null"`
	Description      string                                           `gorm:"type:text"`
	CategoryID       *uuid.UUID                                       `gorm:"type:uuid"`
	Category         *categorymodel.Category                          `gorm:"foreignKey:CategoryID;references:ID;constraint:OnUpdate:CASCADE,OnDelete:SET NULL"`
	Visibility       CommunityVisibility                              `gorm:"type:varchar(10);not null;default:'PUBLIC'"`
	BannerObjectName string                                           `gorm:"type:varchar(500)"`
	MemberCount      int                                              `gorm:"not null;default:1"`
	TopMembers       []communitydiscovermodel.DiscoverCommunityMember `gorm:"-"`
	CreatedAt        time.Time                                        
	UpdatedAt        time.Time
}
