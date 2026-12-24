package hashtagmodel

import (
	"time"

	"github.com/google/uuid"
	"gorm.io/gorm"

	threadmodel "github.com/sunibgram/domain/model/thread"
)

type Hashtag struct {
	ID        uuid.UUID `gorm:"type:uuid;primaryKey"`
	Name      string    `gorm:"type:varchar(255);not null"`
	CreatedAt time.Time `gorm:"type:timestamptz"`
}

func (h *Hashtag) BeforeCreate(tx *gorm.DB) error {
	if h.ID == uuid.Nil {
		h.ID = uuid.New()
	}
	return nil
}

type ThreadHashtag struct {
	ThreadID  uint               `gorm:"primaryKey;column:thread_id"`
	HashtagID uuid.UUID          `gorm:"type:uuid;primaryKey;column:hashtag_id"`
	CreatedAt time.Time          `gorm:"type:timestamptz"`
	Thread    threadmodel.Thread `gorm:"foreignKey:ThreadID;references:ThreadID;constraint:OnDelete:CASCADE"`
	Hashtag   Hashtag            `gorm:"foreignKey:HashtagID;references:ID;constraint:OnDelete:CASCADE"`
}

// Topic is a hashtag that more than one person posted about. Faculty is set when more than half of
// the posts come from it.
type Topic struct {
	Name    string `json:"name"`
	Posts   int    `json:"posts"`
	Faculty string `json:"faculty"`
}

// Topics are counted over one day, or over a week when the day is quiet.
type Topics struct {
	Days  int     `json:"days"`
	Items []Topic `json:"data"`
}
