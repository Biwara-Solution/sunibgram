package chatuc

import (
	"context"
	"errors"
	"slices"
	"strconv"
	"strings"
	"unicode/utf8"

	"github.com/sunibgram/application/helper"
	chatmodel "github.com/sunibgram/domain/model/chat"
	chatmediamodel "github.com/sunibgram/domain/model/chat_media"
	chatroommodel "github.com/sunibgram/domain/model/chat_room"
	chatrepoiface "github.com/sunibgram/domain/repository/chat"
	chatroomrepoiface "github.com/sunibgram/domain/repository/chat_room"
	threadrepoiface "github.com/sunibgram/domain/repository/thread"
	chatsvciface "github.com/sunibgram/domain/service/chat"
)

type ChatService struct {
	chatRepo   chatrepoiface.IChatRepository
	roomRepo   chatroomrepoiface.IChatRoomRepository
	threadRepo threadrepoiface.IThreadRepository
}

func NewChatService(
	chatRepo chatrepoiface.IChatRepository,
	roomRepo chatroomrepoiface.IChatRoomRepository,
	threadRepo threadrepoiface.IThreadRepository,
) chatsvciface.IChatService {
	return &ChatService{
		chatRepo:   chatRepo,
		roomRepo:   roomRepo,
		threadRepo: threadRepo,
	}
}

// checkNotBlocked seals an existing private room after a block. IsMember alone still passes then.
func (s *ChatService) checkNotBlocked(roomID, userID uint) error {
	blocked, err := s.roomRepo.IsPrivateRoomBlocked(roomID, userID)
	if err != nil {
		return err
	}
	if blocked {
		return errors.New("blocked")
	}
	return nil
}

func (s *ChatService) Send(ctx context.Context, roomID, senderID uint, message *string, gifURL *string, replyToID *uint, sharedThreadID *uint, media ...chatmediamodel.ChatMedia) (*chatmodel.Chat, error) {
	if !s.roomRepo.IsMember(roomID, senderID) {
		return nil, errors.New("forbidden")
	}
	if err := s.checkNotBlocked(roomID, senderID); err != nil {
		return nil, err
	}
	room, err := s.roomRepo.FindByID(roomID)
	if err != nil {
		return nil, errors.New("chat room not found")
	}
	if message != nil {
		trimmed := strings.TrimSpace(*message)
		if trimmed == "" {
			message = nil
		} else {
			if utf8.RuneCountInString(trimmed) > 5000 {
				return nil, errors.New("message must be 5000 characters or less")
			}
			message = &trimmed
		}
	}
	if gifURL != nil {
		trimmed := strings.TrimSpace(*gifURL)
		if utf8.RuneCountInString(trimmed) > 2000 {
			return nil, errors.New("gifURL must be 2000 characters or less")
		}
		*gifURL = trimmed
	}
	if replyToID != nil {
		if original, err := s.chatRepo.FindByID(*replyToID); err != nil || original.RoomID != roomID {
			return nil, errors.New("chat not found")
		}
	}
	roomKey, err := s.roomKey(room)
	if err != nil {
		return nil, err
	}
	if message != nil {
		encrypted, err := helper.ChatEncrypt([]byte(*message), roomKey)
		if err != nil {
			return nil, err
		}
		message = &encrypted
	}
	chat := &chatmodel.Chat{RoomID: roomID, SenderID: senderID, Message: message, GifURL: gifURL, ReplyToID: replyToID, SharedThreadID: sharedThreadID}
	if err := s.chatRepo.Save(chat, media...); err != nil {
		return nil, err
	}
	s.decryptChat(chat, roomKey)
	return chat, nil
}

func (s *ChatService) GetByID(ctx context.Context, chatID uint) (*chatmodel.Chat, error) {
	chat, err := s.chatRepo.FindByID(chatID)
	if err != nil {
		return nil, errors.New("chat not found")
	}
	room, err := s.roomRepo.FindByID(chat.RoomID)
	if err != nil {
		return nil, errors.New("chat room not found")
	}
	roomKey, err := s.roomKey(room)
	if err != nil {
		return nil, err
	}
	s.decryptChat(chat, roomKey)
	return chat, nil
}

func (s *ChatService) GetMessages(roomID, userID uint, cursor string, limit int) (*chatsvciface.MessagePage, error) {
	if !s.roomRepo.IsMember(roomID, userID) {
		return nil, errors.New("forbidden")
	}
	var before uint64
	if cursor != "" {
		var err error
		if before, err = strconv.ParseUint(cursor, 10, 63); err != nil {
			return nil, errors.New("invalid cursor")
		}
	}
	limit = helper.NormalizeLimit(limit, 40)
	chats, err := s.chatRepo.FindByRoomID(roomID, uint(before), limit+1)
	if err != nil {
		return nil, err
	}
	for i := range chats {
		if chats[i].DeletedAt != nil {
			chats[i].Message, chats[i].GifURL, chats[i].ReplyTo, chats[i].SharedThreadID, chats[i].SharedThread = nil, nil, nil, nil, nil
		}
	}
	page := &chatsvciface.MessagePage{Chats: chats}
	if len(chats) > limit {
		page.Chats = chats[:limit]
		page.NextCursor = strconv.FormatUint(uint64(chats[limit-1].ChatID), 10)
	}
	if page.ReadUpTo, page.ReadAt, err = s.roomRepo.ReadUpTo(roomID, userID); err != nil {
		return nil, err
	}
	room, err := s.roomRepo.FindByID(roomID)
	if err != nil {
		return nil, errors.New("chat room not found")
	}
	roomKey, err := s.roomKey(room)
	if err != nil {
		return nil, err
	}
	for i := range page.Chats {
		s.decryptChat(&page.Chats[i], roomKey)
	}
	return page, s.hideSharedPosts(userID, page.Chats)
}

// hideSharedPosts removes shared posts the reader may not open, such as one from a private account.
// Their own post always shows, so an answer to a 24-hour post makes sense after it ended.
func (s *ChatService) hideSharedPosts(userID uint, chats []chatmodel.Chat) error {
	var ids []uint
	for i := range chats {
		if chats[i].SharedThread != nil {
			ids = append(ids, chats[i].SharedThread.ThreadID)
		}
	}
	if len(ids) == 0 {
		return nil
	}
	visible, err := s.threadRepo.VisibleIDs(userID, ids)
	if err != nil {
		return err
	}
	for i := range chats {
		if post := chats[i].SharedThread; post != nil && post.UserID != userID && !slices.Contains(visible, post.ThreadID) {
			chats[i].SharedThread = nil
		}
	}
	return nil
}

func (s *ChatService) Unsend(ctx context.Context, chatID, senderID uint) error {
	chat, err := s.chatRepo.FindByID(chatID)
	if err != nil {
		return errors.New("chat not found")
	}
	if chat.SenderID != senderID {
		return errors.New("forbidden")
	}
	return s.chatRepo.SoftDelete(chatID)
}

func (s *ChatService) Delete(ctx context.Context, chatID uint) error {
	return s.chatRepo.Delete(chatID)
}

func (s *ChatService) UpdateMessage(ctx context.Context, chatID, senderID uint, message string) error {
	trimmed := strings.TrimSpace(message)
	if trimmed == "" {
		return errors.New("message must not be empty")
	}
	if utf8.RuneCountInString(trimmed) > 5000 {
		return errors.New("message must be 5000 characters or less")
	}

	chat, err := s.chatRepo.FindByID(chatID)
	if err != nil {
		return errors.New("chat not found")
	}
	if chat.SenderID != senderID {
		return errors.New("forbidden")
	}
	// Someone who left, was removed or is blocked must not reach the others through an old message.
	if !s.roomRepo.IsMember(chat.RoomID, senderID) {
		return errors.New("forbidden")
	}
	if err := s.checkNotBlocked(chat.RoomID, senderID); err != nil {
		return err
	}
	room, err := s.roomRepo.FindByID(chat.RoomID)
	if err != nil {
		return errors.New("chat room not found")
	}
	roomKey, err := s.roomKey(room)
	if err != nil {
		return err
	}
	encrypted, err := helper.ChatEncrypt([]byte(trimmed), roomKey)
	if err != nil {
		return err
	}
	return s.chatRepo.UpdateMessage(chatID, encrypted)
}

func (s *ChatService) MarkRead(roomID, userID, chatID uint) (readUpTo uint, changed, moved bool, err error) {
	if !s.roomRepo.IsMember(roomID, userID) {
		return 0, false, false, errors.New("forbidden")
	}
	// No read receipts to a blocked counterpart in an existing private DM.
	if err := s.checkNotBlocked(roomID, userID); err != nil {
		return 0, false, false, err
	}
	before, _, err := s.roomRepo.ReadUpTo(roomID, userID)
	if err != nil {
		return 0, false, false, err
	}
	if changed, err = s.roomRepo.MarkRead(roomID, userID, chatID); err != nil || !changed {
		return 0, false, false, err
	}
	readUpTo, _, err = s.roomRepo.ReadUpTo(roomID, userID)
	return readUpTo, true, readUpTo != before, err
}

func (s *ChatService) roomKey(room *chatroommodel.ChatRoom) ([]byte, error) {
	if room == nil {
		return nil, errors.New("chat room not found")
	}
	masterKey, err := helper.ChatMasterKeyFromEnv("CHAT_MASTER_KEY")
	if err != nil {
		return nil, err
	}
	if room.EncryptedKey != nil && strings.TrimSpace(*room.EncryptedKey) != "" {
		return helper.ChatDecrypt(*room.EncryptedKey, masterKey)
	}
	roomKey, err := helper.ChatGenerateKey()
	if err != nil {
		return nil, err
	}
	encryptedKey, err := helper.ChatEncrypt(roomKey, masterKey)
	if err != nil {
		return nil, err
	}
	if err := s.roomRepo.UpdateEncryptedKey(room.RoomID, encryptedKey); err != nil {
		return nil, err
	}
	room.EncryptedKey = &encryptedKey
	return roomKey, nil
}

func (s *ChatService) decryptChat(chat *chatmodel.Chat, roomKey []byte) {
	if chat == nil {
		return
	}
	decryptMessage := func(message *string) {
		if message == nil || strings.TrimSpace(*message) == "" {
			return
		}
		plaintext, err := helper.ChatDecrypt(*message, roomKey)
		if err != nil {
			return
		}
		value := string(plaintext)
		*message = value
	}
	decryptMessage(chat.Message)
	if chat.ReplyTo != nil {
		if chat.ReplyTo.DeletedAt != nil {
			chat.ReplyTo.Message, chat.ReplyTo.GifURL = nil, nil
		}
		decryptMessage(chat.ReplyTo.Message)
	}
}
