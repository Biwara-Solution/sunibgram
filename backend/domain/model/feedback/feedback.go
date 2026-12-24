package feedbackmodel

import (
	"errors"
	"strings"
	"time"
	"unicode/utf8"

	"github.com/google/uuid"
	"gorm.io/gorm"

	usermodel "github.com/sunibgram/domain/model/user"
)

const (
	TypeBug            = "bug"
	TypeFeatureRequest = "feature_request"

	StatusOpen       = "open"
	StatusPlanned    = "planned"
	StatusInProgress = "in_progress"
	StatusResolved   = "resolved"
	StatusRejected   = "rejected"
)

type Feedback struct {
	ID        uuid.UUID      `gorm:"type:uuid;primaryKey"`
	UserID    uint           `gorm:"not null"`
	User      usermodel.User `gorm:"foreignKey:UserID;references:UserID;constraint:OnDelete:CASCADE"`
	Type      string         `gorm:"type:varchar(20);not null"`
	Body      string         `gorm:"type:text;not null"`
	Status    string         `gorm:"type:varchar(20);not null;default:'open'"`
	CreatedAt time.Time      `gorm:"type:timestamptz"`
	UpdatedAt time.Time      `gorm:"type:timestamptz"`
}

func (f *Feedback) BeforeCreate(tx *gorm.DB) error {
	if f.ID == uuid.Nil {
		f.ID = uuid.New()
	}
	if f.Status == "" {
		f.Status = StatusOpen
	}
	return nil
}

func ValidateType(t string) error {
	switch t {
	case TypeBug, TypeFeatureRequest:
		return nil
	}
	return errors.New("type must be bug or feature_request")
}

func ValidateStatus(s string) error {
	switch s {
	case StatusOpen, StatusPlanned, StatusInProgress, StatusResolved, StatusRejected:
		return nil
	}
	return errors.New("status must be open, planned, in_progress, resolved, or rejected")
}

func ValidateBody(body string) (string, error) {
	body = strings.TrimSpace(body)
	if body == "" {
		return "", errors.New("body is required")
	}
	if utf8.RuneCountInString(body) > 5000 {
		return "", errors.New("body must be 5000 characters or less")
	}
	return body, nil
}
