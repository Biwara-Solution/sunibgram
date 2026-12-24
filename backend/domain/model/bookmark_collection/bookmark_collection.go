package bookmarkcollectionmodel

import (
	"time"

	usermodel "github.com/sunibgram/domain/model/user"
)

type BookmarkCollection struct {
	ID          uint           `gorm:"primaryKey;autoIncrement" json:"id"`
	UserID      uint           `gorm:"not null" json:"user_id"`
	User        usermodel.User `gorm:"foreignKey:UserID;references:UserID;constraint:OnUpdate:NO ACTION,OnDelete:CASCADE" json:"-"`
	Name        string         `gorm:"type:varchar(50);not null" json:"name"`
	Description *string        `gorm:"type:text" json:"description,omitempty"`
	ItemCount   int            `gorm:"->" json:"item_count"` // counted when it is read
	HasPost     bool           `gorm:"->" json:"has_post"`   // for the post that FindByUserID was asked about
	CreatedAt   time.Time      `json:"created_at"`
	UpdatedAt   time.Time      `json:"updated_at"`
}

type BookmarkCollectionItem struct {
	CollectionID uint               `gorm:"primaryKey;autoIncrement:false" json:"collection_id"`
	Collection   BookmarkCollection `gorm:"foreignKey:CollectionID;references:ID;constraint:OnUpdate:NO ACTION,OnDelete:CASCADE" json:"-"`
	UserID       uint               `gorm:"primaryKey;autoIncrement:false" json:"user_id"`
	ThreadID     uint               `gorm:"primaryKey;autoIncrement:false" json:"thread_id"`
	CreatedAt    time.Time          `json:"created_at"`
}

const MaxCollectionsPerUser = 50
const MaxCollectionNameLen = 50
const MaxCollectionDescriptionLen = 200
