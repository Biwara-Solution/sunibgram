package chatroomrepoiface

import (
	"time"

	chatroommodel "github.com/sunibgram/domain/model/chat_room"
)

// ChatRoomMemberInfo holds basic public info about a room participant.
type ChatRoomMemberInfo struct {
	UserID           uint
	Username         string
	Name             string
	FacultyName      string
	AvatarObjectName string
}

// LastMessageInfo is a short preview of the newest message in a room.
type LastMessageInfo struct {
	ChatID         uint
	SenderID       uint
	SenderUsername string
	Message        *string
	GifURL         *string
	MediaType      string // of the first file
	SharedPost     bool
	CreatedAt      time.Time
}

// RoomForUser is a room as one member sees it. OtherUser is set for private rooms only.
type RoomForUser struct {
	Room        chatroommodel.ChatRoom
	IsMuted     bool
	OtherUser   *ChatRoomMemberInfo
	LastMessage *LastMessageInfo
	UnreadCount int // stops at 100
	IsOwner     bool
	BlockedBy   string // "you", "them" or empty
}

type IChatRoomRepository interface {
	Save(room *chatroommodel.ChatRoom) error
	// SavePrivate creates the room of two people, or returns the one that already exists.
	SavePrivate(room *chatroommodel.ChatRoom, userA, userB uint) (*chatroommodel.ChatRoom, error)
	FindByID(id uint) (*chatroommodel.ChatRoom, error)
	FindPrivateRoom(userA, userB uint) (*chatroommodel.ChatRoom, error)
	// ListForUser returns the rooms of a user, most recently used first, without private rooms
	// where one blocked the other.
	ListForUser(userID uint, cursor string, limit int) (rooms []RoomForUser, nextCursor string, err error)
	FindForUser(roomID, userID uint) (*RoomForUser, error)
	// FindMembers leaves out people in a block with the viewer. A zero viewer sees everyone.
	FindMembers(roomID, viewerID uint) ([]ChatRoomMemberInfo, error)
	IsMember(roomID, userID uint) bool
	// IsPrivateRoomBlocked reports whether one of the two people in a private room blocked the
	// other. It is false for groups.
	IsPrivateRoomBlocked(roomID, userID uint) (bool, error)
	AddMember(roomID, userID uint) error
	AddMembersBulk(roomID uint, userIDs []uint) error
	UpdateEncryptedKey(roomID uint, encryptedKey string) error
	RemoveMember(roomID, userID uint) error
	UpdateGroup(roomID uint, name string, description *string, avatarURL *string) error
	// MediaObjectNamesByRoom returns the storage object names of all chat media
	// in a room, so the caller can delete them from object storage before/around
	// DeleteGroup (which removes only the DB rows).
	MediaObjectNamesByRoom(roomID uint) ([]string, error)
	DeleteGroup(roomID uint) error
	ToggleMute(roomID, userID uint) (bool, error)
	// MarkRead moves a member forward to a message of the room and reports whether that changed.
	MarkRead(roomID, userID, chatID uint) (bool, error)
	// ReadUpTo returns the newest message that every member has read, and when someone other than
	// the viewer last read.
	ReadUpTo(roomID, viewerID uint) (uint, *time.Time, error)
	// OwnerID returns who may delete a group and remove people from it.
	OwnerID(roomID uint) (uint, error)
	MemberIDs(roomID uint) ([]uint, error)
	// PrivatePartnerIDs returns everyone the user has a private room with.
	PrivatePartnerIDs(userID uint) ([]uint, error)
	// UnreadRooms returns the rooms with unread messages and the muted rooms.
	UnreadRooms(userID uint) (unread, muted []uint, err error)
}
