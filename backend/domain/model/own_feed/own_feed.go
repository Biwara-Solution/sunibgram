package ownfeedmodel

import (
	"errors"
	"strings"
	"time"
	"unicode/utf8"
)

const (
	MaxPerUser  = 20
	MaxTopics   = 5
	MaxPeople   = 50
	MaxNameLen  = 40
	MinTopicLen = 2
	MaxTopicLen = 40
	MaxOrder    = 2*MaxPerUser + 2
)

// Feed shows the newest posts about its topics or by its people. Everyone who opens a shared feed
// sees only the posts that they may see themselves.
type Feed struct {
	FeedID    uint     `gorm:"primaryKey;autoIncrement"`
	UserID    uint     `gorm:"not null"`
	Name      string   `gorm:"type:varchar(40);not null"`
	Topics    []string `gorm:"type:jsonb;serializer:json"`
	IsPublic  bool
	CreatedAt time.Time

	OwnerName string `gorm:"->"`
	Added     bool   `gorm:"->"` // the reader added this feed of someone else
	PeopleIDs []uint `gorm:"-"`
}

// Clean tidies what the student typed and says what is wrong with it.
func (f *Feed) Clean() error {
	f.Name = strings.Join(strings.Fields(f.Name), " ")
	if f.Name == "" {
		return errors.New("feed name is required")
	}
	if utf8.RuneCountInString(f.Name) > MaxNameLen {
		return errors.New("feed name is too long")
	}
	topics := []string{}
	seen := map[string]bool{}
	for _, topic := range f.Topics {
		topic = strings.ToLower(strings.Join(strings.Fields(strings.TrimLeft(strings.TrimSpace(topic), "#")), " "))
		if topic == "" || seen[topic] {
			continue
		}
		if n := utf8.RuneCountInString(topic); n < MinTopicLen || n > MaxTopicLen {
			return errors.New("a feed topic has 2 to 40 characters")
		}
		seen[topic] = true
		topics = append(topics, topic)
	}
	f.Topics = topics
	if len(f.Topics) > MaxTopics {
		return errors.New("a feed has up to 5 topics")
	}
	if len(f.PeopleIDs) > MaxPeople {
		return errors.New("a feed has up to 50 people")
	}
	if len(f.Topics) == 0 && len(f.PeopleIDs) == 0 {
		return errors.New("a feed needs a topic or a person")
	}
	return nil
}
