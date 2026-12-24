package threadmodel

import (
	"errors"
	"time"
	"unicode/utf8"

	communitymodel "github.com/sunibgram/domain/model/community"
	usermodel "github.com/sunibgram/domain/model/user"
)

type ThreadType string

const (
	ThreadTypePost   ThreadType = "POST"
	ThreadTypeReply  ThreadType = "REPLY"
	ThreadTypeRepost ThreadType = "REPOST"
)

type ReplyPermission string

const (
	ReplyPermissionEveryone  ReplyPermission = "EVERYONE"
	ReplyPermissionFollowing ReplyPermission = "FOLLOWING"
	ReplyPermissionMutual    ReplyPermission = "MUTUAL"
)

// Why a post is in the archive. See migration 0020.
const (
	ArchivedByAuthor = "author"
	ArchiveNever     = "never"
	ArchivedAfterDay = "day"
)

// DayPostLasts is how long a 24-hour post is up.
const DayPostLasts = 24 * time.Hour

func IsValidReplyPermission(v string) bool {
	switch ReplyPermission(v) {
	case ReplyPermissionEveryone, ReplyPermissionFollowing, ReplyPermissionMutual:
		return true
	}
	return false
}

type Thread struct {
	ThreadID         uint           `gorm:"primaryKey;autoIncrement"`
	UserID           uint           `gorm:"not null"`
	User             usermodel.User `gorm:"foreignKey:UserID;references:UserID"`
	CommunityID      *uint
	Community        *communitymodel.Community `gorm:"foreignKey:CommunityID;references:CommunityID"`
	Type             ThreadType                `gorm:"type:varchar(10);not null;default:'POST'"`
	Content          string                    `gorm:"type:text;not null"`
	ReplyPermission  ReplyPermission           `gorm:"type:varchar(16);not null;default:'EVERYONE'"`
	ParentID         *uint
	RootID           *uint
	OriginalThreadID *uint
	OriginalThread   *Thread `gorm:"foreignKey:OriginalThreadID;references:ThreadID"`
	LikeCount        int     `gorm:"not null;default:0"`
	RepostCount      int     `gorm:"not null;default:0"`
	BookmarkCount    int     `gorm:"not null;default:0"`
	CommentCount     int     `gorm:"not null;default:0"`
	ShareCount       int     `gorm:"not null;default:0"`
	FeedScore        float64 `gorm:"column:feed_score;default:0"`
	ArchivedAt       *time.Time
	ArchiveRule      *string
	CreatedAt        time.Time
	UpdatedAt        time.Time
	ThreadEvents     []ThreadEvent `gorm:"foreignKey:ThreadID;references:ThreadID"`
	EventID          *string       `gorm:"-"`
}

// IsQuote says that the post shows another one under its own words. That one can be gone.
func (t *Thread) IsQuote() bool {
	return t.Type != ThreadTypeRepost && t.OriginalThreadID != nil
}

func (t *Thread) IsArchived() bool {
	return t.ArchivedAt != nil && !t.ArchivedAt.After(time.Now())
}

// IsDayPost says that the post is, or was, up for 24 hours. Only its author sees the numbers, and
// replies go to the author as a message.
func (t *Thread) IsDayPost() bool {
	return t.ArchiveRule != nil && *t.ArchiveRule == ArchivedAfterDay
}

// Shown is the post itself, or the one a repost shows.
func (t *Thread) Shown() *Thread {
	if t.Type == ThreadTypeRepost && t.OriginalThread != nil {
		return t.OriginalThread
	}
	return t
}

// ValidateContent takes a text without the spaces around it.
func ValidateContent(content string) error {
	if utf8.RuneCountInString(content) > 500 {
		return errors.New("content must be 500 characters or less")
	}
	return nil
}
