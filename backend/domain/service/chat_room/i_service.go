package chatroomsvciface

import (
	"context"
	"mime/multipart"
	"time"

	chatroommodel "github.com/sunibgram/domain/model/chat_room"
)

// RoomParticipant is the other user in a private chat room, or a group member.
type RoomParticipant struct {
	UserID      uint
	Username    string
	Name        string
	FacultyName string
	AvatarURL   string
}

// LastMessage is a lightweight preview of the most recent message in a room.
type LastMessage struct {
	ChatID         uint
	SenderID       uint
	SenderUsername string
	Message        *string
	GifURL         *string
	MediaType      string
	SharedPost     bool
	CreatedAt      time.Time
}

// ChatRoomWithParticipant pairs a room with its other participant (private rooms only).
type ChatRoomWithParticipant struct {
	chatroommodel.ChatRoom
	OtherUser   *RoomParticipant
	IsMuted     bool
	LastMessage *LastMessage
	UnreadCount int
	IsOwner     bool
	BlockedBy   string
}

type IChatRoomService interface {
	CreatePrivate(ctx context.Context, initiatorID, targetUserID uint) (*chatroommodel.ChatRoom, error)
	CreateGroup(ctx context.Context, creatorID uint, name string, description *string, memberIDs []uint) (*chatroommodel.ChatRoom, error)
	AddMemberToGroup(ctx context.Context, roomID, requesterID uint, newUserIDs []uint) (*chatroommodel.ChatRoom, []uint, error)
	UpdateGroup(ctx context.Context, roomID, requesterID uint, name string, description *string, avatarFile *multipart.FileHeader) error
	DeleteGroup(ctx context.Context, roomID, requesterID uint) error
	// RemoveMember takes someone out of a group. Only its owner may.
	RemoveMember(ctx context.Context, roomID, requesterID, userID uint) error
	LeaveGroup(ctx context.Context, roomID, userID uint) error
	GetGroupMembers(ctx context.Context, roomID, requesterID uint) ([]RoomParticipant, error)
	// ListRooms returns the rooms of a user, most recently used first.
	ListRooms(userID uint, cursor string, limit int) (rooms []ChatRoomWithParticipant, nextCursor string, err error)
	// GetRoomForUser returns a room with the other participant's info as seen by viewingUserID.
	GetRoomForUser(roomID, viewingUserID uint) (*ChatRoomWithParticipant, error)
	MemberIDs(roomID uint) ([]uint, error)
	// PrivatePartnerIDs returns everyone the user has a private room with.
	PrivatePartnerIDs(userID uint) ([]uint, error)
	// UnreadRooms returns the rooms with unread messages and the muted rooms.
	UnreadRooms(userID uint) (unread, muted []uint, err error)
	GetByID(roomID, userID uint) (*chatroommodel.ChatRoom, error)
	// TypingAudience returns who may see that userID types in the room: nobody when userID is not
	// a member or one of the two people in a private room blocked the other.
	TypingAudience(roomID, userID uint) []uint
	ToggleMute(ctx context.Context, roomID, userID uint) (bool, error)
}
