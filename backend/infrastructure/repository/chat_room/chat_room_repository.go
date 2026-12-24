package chatroomrepo

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"time"

	"gorm.io/gorm"
	"gorm.io/gorm/clause"

	chatmodel "github.com/sunibgram/domain/model/chat"
	chatroommodel "github.com/sunibgram/domain/model/chat_room"
	chatroommembermodel "github.com/sunibgram/domain/model/chat_room_member"
	chatroomrepoiface "github.com/sunibgram/domain/repository/chat_room"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

type ChatRoomRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
	cache   *cache.Cache
}

func NewChatRoomRepository(writeDB, readDB *gorm.DB, c *cache.Cache) chatroomrepoiface.IChatRoomRepository {
	return &ChatRoomRepository{writeDB: writeDB, readDB: readDB, cache: c}
}

func (r *ChatRoomRepository) Save(room *chatroommodel.ChatRoom) error {
	return r.writeDB.Create(room).Error
}

func (r *ChatRoomRepository) FindByID(id uint) (*chatroommodel.ChatRoom, error) {
	var room chatroommodel.ChatRoom
	ctx := context.Background()
	key := fmt.Sprintf("chat:room:%d", id)
	if err := r.cache.Get(ctx, key, &room); err == nil {
		return &room, nil
	}

	err := r.readDB.First(&room, id).Error
	if err == nil {
		_ = r.cache.Fill(ctx, key, room, cache.DefaultTTL)
	}
	return &room, err
}

// ownerSQL finds who may delete the group r and remove people: whoever has been in it the longest.
// That is the person who started it, until they leave or delete their account.
var ownerSQL = `(SELECT o.user_id FROM chat_room_members o WHERE o.room_id = r.room_id AND ` + infrarepoShared.NotLeaving("o.user_id") + `
	ORDER BY o.joined_at NULLS FIRST, o.user_id LIMIT 1)`

// roomForUserSQL reads one page of rooms first, then looks up the rest for those rooms only. A private
// room whose other person deleted their account stays, without a name, and nothing can be sent.
var roomForUserSQL = `
	WITH page AS (
		SELECT r.*, m.is_muted, m.last_read_chat_id, other.user_id AS other_id,
			r.type = 'group' AND m.user_id = ` + ownerSQL + ` AS is_owner,
			CASE WHEN r.type = 'group' THEN ''
				WHEN other.user_id IS NULL OR NOT ` + infrarepoShared.NotLeaving("other.user_id") + ` THEN 'them'
				WHEN EXISTS (SELECT 1 FROM user_blocks WHERE blocker_id = @user AND blocked_id = other.user_id) THEN 'you'
				WHEN EXISTS (SELECT 1 FROM user_blocks WHERE blocker_id = other.user_id AND blocked_id = @user) THEN 'them'
				ELSE '' END AS blocked_by
		FROM chat_room_members m
		JOIN chat_rooms r ON r.room_id = m.room_id
		LEFT JOIN LATERAL (
			SELECT o.user_id FROM chat_room_members o
			WHERE r.type = 'private' AND o.room_id = r.room_id AND o.user_id <> @user LIMIT 1
		) other ON true
		WHERE m.user_id = @user %s
		ORDER BY r.updated_at DESC, r.room_id DESC LIMIT @limit
	)
	SELECT page.*,
		u.user_name AS other_username, u.name AS other_name,
		COALESCE(f.faculty_name, '') AS other_faculty, COALESCE(up.avatar_object_name, '') AS other_avatar,
		last.chat_id AS last_id, last.sender_id AS last_sender, last.message AS last_message,
		last.gif_url AS last_gif, last.created_at AS last_at, last.media_type AS last_media,
		last.shared AS last_shared, last.user_name AS last_username,
		unread.total AS unread
	FROM page
	LEFT JOIN users u ON u.user_id = page.other_id AND u.delete_after IS NULL
	LEFT JOIN user_profiles up ON up.user_id = page.other_id
	LEFT JOIN user_faculties uf ON uf.user_id = page.other_id
	LEFT JOIN faculties f ON f.faculty_id = uf.faculty_id
	LEFT JOIN LATERAL (
		SELECT c.chat_id, c.sender_id, c.message, c.gif_url, c.created_at,
			CASE WHEN s.delete_after IS NULL THEN s.user_name ELSE '' END AS user_name,
			c.shared_thread_id IS NOT NULL AS shared,
			(SELECT cm.media_type FROM chat_media cm WHERE cm.chat_id = c.chat_id ORDER BY cm.media_id LIMIT 1) AS media_type
		FROM chats c JOIN users s ON s.user_id = c.sender_id WHERE c.room_id = page.room_id AND c.deleted_at IS NULL
		ORDER BY c.chat_id DESC LIMIT 1
	) last ON true
	LEFT JOIN LATERAL (
		SELECT count(*) AS total FROM (
			SELECT 1 FROM chats c
			WHERE c.room_id = page.room_id AND c.deleted_at IS NULL
				AND c.chat_id > page.last_read_chat_id AND c.sender_id <> @user
			LIMIT 100
		) newer
	) unread ON true
	ORDER BY page.updated_at DESC, page.room_id DESC`

func (r *ChatRoomRepository) roomsForUser(userID uint, where string, limit int, args ...any) ([]chatroomrepoiface.RoomForUser, error) {
	var rows []struct {
		chatroommodel.ChatRoom
		IsMuted       bool
		OtherID       *uint
		OtherUsername string
		OtherName     string
		OtherFaculty  string
		OtherAvatar   string
		LastID        *uint
		LastSender    uint
		LastMessage   *string
		LastGif       *string
		LastAt        time.Time
		LastMedia     string
		LastShared    bool
		LastUsername  string
		IsOwner       bool
		BlockedBy     string
		Unread        int
	}
	args = append(args, sql.Named("user", userID), sql.Named("limit", limit))
	if err := r.readDB.Raw(fmt.Sprintf(roomForUserSQL, where), args...).Scan(&rows).Error; err != nil {
		return nil, err
	}
	rooms := make([]chatroomrepoiface.RoomForUser, len(rows))
	for i, row := range rows {
		rooms[i] = chatroomrepoiface.RoomForUser{Room: row.ChatRoom, IsMuted: row.IsMuted, UnreadCount: row.Unread, IsOwner: row.IsOwner, BlockedBy: row.BlockedBy}
		if row.OtherID != nil && row.OtherUsername != "" {
			rooms[i].OtherUser = &chatroomrepoiface.ChatRoomMemberInfo{
				UserID: *row.OtherID, Username: row.OtherUsername, Name: row.OtherName,
				FacultyName: row.OtherFaculty, AvatarObjectName: row.OtherAvatar,
			}
		}
		if row.LastID != nil {
			rooms[i].LastMessage = &chatroomrepoiface.LastMessageInfo{
				ChatID: *row.LastID, SenderID: row.LastSender, Message: row.LastMessage,
				GifURL: row.LastGif, MediaType: row.LastMedia, CreatedAt: row.LastAt,
				SenderUsername: row.LastUsername, SharedPost: row.LastShared,
			}
		}
	}
	return rooms, nil
}

func (r *ChatRoomRepository) ListForUser(userID uint, cursor string, limit int) ([]chatroomrepoiface.RoomForUser, string, error) {
	where := `AND NOT EXISTS (SELECT 1 FROM user_blocks b
		WHERE (b.blocker_id = @user AND b.blocked_id = other.user_id)
		   OR (b.blocker_id = other.user_id AND b.blocked_id = @user))`
	var args []any
	if cursor != "" {
		var micros int64
		var roomID uint
		if n, _ := fmt.Sscanf(cursor, "%d_%d", &micros, &roomID); n != 2 {
			return nil, "", errors.New("invalid cursor")
		}
		where += " AND (r.updated_at, r.room_id) < (@at, @room)"
		args = append(args, sql.Named("at", time.UnixMicro(micros)), sql.Named("room", roomID))
	}
	rooms, err := r.roomsForUser(userID, where, limit+1, args...)
	if err != nil || len(rooms) <= limit {
		return rooms, "", err
	}
	last := rooms[limit-1].Room
	return rooms[:limit], fmt.Sprintf("%d_%d", last.UpdatedAt.UnixMicro(), last.RoomID), nil
}

func (r *ChatRoomRepository) FindForUser(roomID, userID uint) (*chatroomrepoiface.RoomForUser, error) {
	rooms, err := r.roomsForUser(userID, "AND r.room_id = @room", 1, sql.Named("room", roomID))
	if err != nil {
		return nil, err
	}
	if len(rooms) == 0 {
		return nil, gorm.ErrRecordNotFound
	}
	return &rooms[0], nil
}

func (r *ChatRoomRepository) SavePrivate(room *chatroommodel.ChatRoom, userA, userB uint) (*chatroommodel.ChatRoom, error) {
	pair := chatroommodel.PairKey(userA, userB)
	room.PairKey, room.MemberCount = &pair, 2
	saved := room
	err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		created := tx.Clauses(clause.OnConflict{Columns: []clause.Column{{Name: "pair_key"}}, DoNothing: true}).Create(room)
		if created.Error != nil {
			return created.Error
		}
		if created.RowsAffected == 0 {
			saved = &chatroommodel.ChatRoom{}
			return tx.Where("pair_key = ?", pair).First(saved).Error
		}
		now := time.Now()
		return tx.Create(&[]chatroommembermodel.ChatRoomMember{
			{RoomID: room.RoomID, UserID: userA, JoinedAt: now},
			{RoomID: room.RoomID, UserID: userB, JoinedAt: now},
		}).Error
	})
	return saved, err
}

func (r *ChatRoomRepository) FindPrivateRoom(userA, userB uint) (*chatroommodel.ChatRoom, error) {
	var room chatroommodel.ChatRoom
	err := r.readDB.Where("pair_key = ?", chatroommodel.PairKey(userA, userB)).First(&room).Error
	return &room, err
}

// IsPrivateRoomBlocked is also true when the other person deleted their account.
func (r *ChatRoomRepository) IsPrivateRoomBlocked(roomID, userID uint) (bool, error) {
	var blocked bool
	err := r.readDB.Raw(`SELECT EXISTS (
		SELECT 1 FROM chat_rooms r WHERE r.room_id = @room AND r.type = 'private' AND NOT EXISTS (
			SELECT 1 FROM chat_room_members o WHERE o.room_id = r.room_id AND o.user_id <> @user
				AND `+infrarepoShared.NotLeaving("o.user_id")+`
				AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE (b.blocker_id = @user AND b.blocked_id = o.user_id)
					OR (b.blocker_id = o.user_id AND b.blocked_id = @user))))`,
		sql.Named("room", roomID), sql.Named("user", userID)).Scan(&blocked).Error
	return blocked, err
}

func (r *ChatRoomRepository) MarkRead(roomID, userID, chatID uint) (bool, error) {
	result := r.writeDB.Model(&chatroommembermodel.ChatRoomMember{}).
		Where("room_id = ? AND user_id = ? AND last_read_chat_id < ?", roomID, userID, chatID).
		Where("EXISTS (SELECT 1 FROM chats WHERE chat_id = ? AND room_id = ?)", chatID, roomID).
		UpdateColumns(map[string]any{"last_read_chat_id": chatID, "last_read_at": time.Now()})
	return result.RowsAffected > 0, result.Error
}

func (r *ChatRoomRepository) ReadUpTo(roomID, viewerID uint) (uint, *time.Time, error) {
	var read struct {
		ChatID uint
		ReadAt *time.Time
	}
	err := r.writeDB.Model(&chatroommembermodel.ChatRoomMember{}).Where("room_id = ?", roomID).
		Where(infrarepoShared.NotLeaving("chat_room_members.user_id")).
		Select("COALESCE(min(last_read_chat_id), 0) AS chat_id, max(last_read_at) FILTER (WHERE user_id <> ?) AS read_at", viewerID).
		Scan(&read).Error
	return read.ChatID, read.ReadAt, err
}

func (r *ChatRoomRepository) OwnerID(roomID uint) (uint, error) {
	var userID uint
	err := r.writeDB.Raw("SELECT "+ownerSQL+" FROM chat_rooms r WHERE r.room_id = ?", roomID).Scan(&userID).Error
	return userID, err
}

func (r *ChatRoomRepository) IsMember(roomID, userID uint) bool {
	ctx := context.Background()
	key := fmt.Sprintf("chat:member:%d:%d", roomID, userID)
	var cached bool
	if err := r.cache.Get(ctx, key, &cached); err == nil {
		return cached
	}

	var count int64
	if err := r.readDB.Model(&chatroommembermodel.ChatRoomMember{}).
		Where("room_id = ? AND user_id = ?", roomID, userID).
		Count(&count).Error; err != nil {
		return false
	}
	isMember := count > 0
	_ = r.cache.Fill(ctx, key, isMember, cache.DefaultTTL)
	return isMember
}

func (r *ChatRoomRepository) AddMember(roomID, userID uint) error {
	return r.AddMembersBulk(roomID, []uint{userID})
}

// AddMembersBulk skips people who are already in. Messages from before they joined are not unread.
func (r *ChatRoomRepository) AddMembersBulk(roomID uint, userIDs []uint) error {
	if len(userIDs) == 0 {
		return nil
	}
	keys := []string{fmt.Sprintf("chat:room:%d", roomID)}
	for _, uid := range userIDs {
		keys = append(keys, fmt.Sprintf("chat:member:%d:%d", roomID, uid))
	}
	err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		var newest uint
		if err := tx.Model(&chatmodel.Chat{}).Where("room_id = ?", roomID).
			Select("COALESCE(max(chat_id), 0)").Scan(&newest).Error; err != nil {
			return err
		}
		now := time.Now()
		members := make([]chatroommembermodel.ChatRoomMember, len(userIDs))
		for i, uid := range userIDs {
			members[i] = chatroommembermodel.ChatRoomMember{RoomID: roomID, UserID: uid, JoinedAt: now, LastReadChatID: newest}
		}
		added := tx.Clauses(clause.OnConflict{DoNothing: true}).Create(&members)
		if added.Error != nil {
			return added.Error
		}
		// Checked here again, because two people can add someone at the same moment.
		counted := tx.Model(&chatroommodel.ChatRoom{}).Where("room_id = ? AND member_count + ? <= ?", roomID, added.RowsAffected, chatroommodel.MaxMembers).
			UpdateColumn("member_count", gorm.Expr("member_count + ?", added.RowsAffected))
		if counted.Error == nil && counted.RowsAffected == 0 {
			return errors.New("group is full")
		}
		return counted.Error
	})
	if err != nil {
		return err
	}
	_ = r.cache.Forget(context.Background(), keys...)
	return nil
}

func (r *ChatRoomRepository) UpdateEncryptedKey(roomID uint, encryptedKey string) error {
	err := r.writeDB.Model(&chatroommodel.ChatRoom{}).
		Where("room_id = ?", roomID).
		Update("encrypted_key", encryptedKey).Error
	if err != nil {
		return err
	}
	_ = r.cache.Forget(context.Background(), fmt.Sprintf("chat:room:%d", roomID)) // saved, with or without Redis
	return nil
}

func (r *ChatRoomRepository) RemoveMember(roomID, userID uint) error {
	if err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		left := tx.Where("room_id = ? AND user_id = ?", roomID, userID).Delete(&chatroommembermodel.ChatRoomMember{})
		if left.Error != nil || left.RowsAffected == 0 {
			return left.Error
		}
		return tx.Model(&chatroommodel.ChatRoom{}).Where("room_id = ?", roomID).
			UpdateColumn("member_count", gorm.Expr("GREATEST(member_count - 1, 0)")).Error
	}); err != nil {
		return err
	}
	_ = r.cache.Forget(context.Background(), fmt.Sprintf("chat:member:%d:%d", roomID, userID), fmt.Sprintf("chat:room:%d", roomID))
	return nil
}

func (r *ChatRoomRepository) UpdateGroup(roomID uint, name string, description *string, avatarURL *string) error {
	updates := map[string]any{
		"name":        name,
		"description": description,
	}
	if avatarURL != nil {
		updates["avatar_url"] = *avatarURL
	}
	err := r.writeDB.Model(&chatroommodel.ChatRoom{}).
		Where("room_id = ?", roomID).
		Updates(updates).Error
	if err != nil {
		return err
	}
	_ = r.cache.Forget(context.Background(), fmt.Sprintf("chat:room:%d", roomID)) // saved, with or without Redis
	return nil
}

func (r *ChatRoomRepository) DeleteGroup(roomID uint) error {
	var userIDs []uint
	if err := r.readDB.Model(&chatroommembermodel.ChatRoomMember{}).
		Where("room_id = ?", roomID).
		Pluck("user_id", &userIDs).Error; err != nil {
		return err
	}
	// The database removes the messages, files and members of the room with it.
	if err := r.writeDB.Delete(&chatroommodel.ChatRoom{}, "room_id = ? AND type = ?", roomID, chatroommodel.ChatRoomTypeGroup).Error; err != nil {
		return err
	}
	keys := []string{fmt.Sprintf("chat:room:%d", roomID)}
	for _, userID := range userIDs {
		keys = append(keys, fmt.Sprintf("chat:member:%d:%d", roomID, userID))
	}
	_ = r.cache.Forget(context.Background(), keys...) // the group is gone either way
	return nil
}

func (r *ChatRoomRepository) FindMembers(roomID, viewerID uint) ([]chatroomrepoiface.ChatRoomMemberInfo, error) {
	var members []chatroomrepoiface.ChatRoomMemberInfo
	err := r.readDB.Raw(`
		SELECT u.user_id, u.user_name AS username, u.name,
		       COALESCE(f.faculty_name, '') AS faculty_name,
		       COALESCE(up.avatar_object_name, '') AS avatar_object_name
		FROM chat_room_members crm
		JOIN users u ON u.user_id = crm.user_id
		LEFT JOIN user_profiles up ON up.user_id = u.user_id
		LEFT JOIN user_faculties uf ON uf.user_id = u.user_id
		LEFT JOIN faculties f ON f.faculty_id = uf.faculty_id
		WHERE crm.room_id = @room AND u.delete_after IS NULL AND NOT EXISTS (
			SELECT 1 FROM user_blocks b
			WHERE (b.blocker_id = @viewer AND b.blocked_id = u.user_id)
			   OR (b.blocker_id = u.user_id AND b.blocked_id = @viewer))
		ORDER BY crm.joined_at, u.user_id`,
		sql.Named("room", roomID), sql.Named("viewer", viewerID),
	).Scan(&members).Error
	return members, err
}

func (r *ChatRoomRepository) MemberIDs(roomID uint) ([]uint, error) {
	var ids []uint
	err := r.writeDB.Model(&chatroommembermodel.ChatRoomMember{}).Where("room_id = ?", roomID).Pluck("user_id", &ids).Error
	return ids, err
}

func (r *ChatRoomRepository) PrivatePartnerIDs(userID uint) ([]uint, error) {
	var ids []uint
	err := r.readDB.Raw(`SELECT o.user_id FROM chat_room_members m
		JOIN chat_rooms r ON r.room_id = m.room_id AND r.type = 'private'
		JOIN chat_room_members o ON o.room_id = m.room_id AND o.user_id <> m.user_id
		WHERE m.user_id = ?`, userID).Scan(&ids).Error
	return ids, err
}

func (r *ChatRoomRepository) UnreadRooms(userID uint) (unread, muted []uint, err error) {
	var rooms []struct {
		RoomID          uint
		IsMuted, Unread bool
	}
	err = r.readDB.Raw(`SELECT * FROM (
			SELECT m.room_id, m.is_muted, EXISTS (
				SELECT 1 FROM chats c WHERE c.room_id = m.room_id AND c.chat_id > m.last_read_chat_id
					AND c.deleted_at IS NULL AND c.sender_id <> @user
			) AND NOT EXISTS (
				SELECT 1 FROM chat_rooms r
				JOIN chat_room_members o ON o.room_id = r.room_id AND o.user_id <> @user
				JOIN user_blocks b ON (b.blocker_id = @user AND b.blocked_id = o.user_id)
					OR (b.blocker_id = o.user_id AND b.blocked_id = @user)
				WHERE r.room_id = m.room_id AND r.type = 'private'
			) AS unread
			FROM chat_room_members m WHERE m.user_id = @user
		) rooms WHERE unread OR is_muted`, sql.Named("user", userID)).Scan(&rooms).Error
	unread, muted = []uint{}, []uint{}
	for _, room := range rooms {
		if room.Unread {
			unread = append(unread, room.RoomID)
		}
		if room.IsMuted {
			muted = append(muted, room.RoomID)
		}
	}
	return unread, muted, err
}

func (r *ChatRoomRepository) ToggleMute(roomID, userID uint) (bool, error) {
	var member chatroommembermodel.ChatRoomMember
	if err := r.readDB.Where("room_id = ? AND user_id = ?", roomID, userID).First(&member).Error; err != nil {
		return false, err
	}
	newState := !member.IsMuted
	err := r.writeDB.Model(&chatroommembermodel.ChatRoomMember{}).
		Where("room_id = ? AND user_id = ?", roomID, userID).
		UpdateColumn("is_muted", newState).Error
	return newState, err
}

func (r *ChatRoomRepository) MembersAmong(roomID uint, people []uint) (members []uint, err error) {
	err = r.readDB.Table("chat_room_members").Where("room_id = ? AND user_id IN ?", roomID, people).Pluck("user_id", &members).Error
	return members, err
}
