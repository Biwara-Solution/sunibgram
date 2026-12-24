package chatroomuc

import (
	"context"
	"errors"
	"fmt"
	"log"
	"mime/multipart"
	"slices"
	"strings"
	"unicode/utf8"

	"github.com/sunibgram/application/helper"
	storageuc "github.com/sunibgram/application/usecase/storage"
	chatroommodel "github.com/sunibgram/domain/model/chat_room"
	chatroomrepoiface "github.com/sunibgram/domain/repository/chat_room"
	userrepoiface "github.com/sunibgram/domain/repository/user"
	userblockrepoiface "github.com/sunibgram/domain/repository/user_block"
	chatroomsvciface "github.com/sunibgram/domain/service/chat_room"
)

const maxGroupMembers = 100

type ChatRoomService struct {
	roomRepo       chatroomrepoiface.IChatRoomRepository
	userRepo       userrepoiface.IUserRepository
	blockRepo      userblockrepoiface.IUserBlockRepository
	storageUsecase *storageuc.StorageUsecase
}

func NewChatRoomService(roomRepo chatroomrepoiface.IChatRoomRepository, userRepo userrepoiface.IUserRepository, blockRepo userblockrepoiface.IUserBlockRepository, storageUsecase *storageuc.StorageUsecase) chatroomsvciface.IChatRoomService {
	return &ChatRoomService{roomRepo: roomRepo, userRepo: userRepo, blockRepo: blockRepo, storageUsecase: storageUsecase}
}

func (s *ChatRoomService) CreatePrivate(ctx context.Context, initiatorID, targetUserID uint) (*chatroommodel.ChatRoom, error) {
	if initiatorID == targetUserID {
		return nil, errors.New("cannot create private room with yourself")
	}
	if _, err := s.userRepo.FindByID(targetUserID); err != nil {
		return nil, errors.New("target user not found")
	}
	blocked, err := s.blockRepo.IsBlocked(initiatorID, targetUserID)
	if err != nil {
		return nil, err
	}
	if blocked {
		return nil, errors.New("blocked")
	}
	if room, err := s.roomRepo.FindPrivateRoom(initiatorID, targetUserID); err == nil {
		if _, err := s.roomKey(room); err != nil {
			return nil, err
		}
		return room, nil
	}

	room := &chatroommodel.ChatRoom{Type: chatroommodel.ChatRoomTypePrivate}
	if err := s.assignRoomKey(room); err != nil {
		return nil, err
	}
	return s.roomRepo.SavePrivate(room, initiatorID, targetUserID)
}

func (s *ChatRoomService) CreateGroup(ctx context.Context, creatorID uint, name string, description *string, memberIDs []uint) (*chatroommodel.ChatRoom, error) {
	name = strings.TrimSpace(name)
	if name == "" {
		return nil, errors.New("name is required")
	}
	if utf8.RuneCountInString(name) > 100 {
		return nil, errors.New("name must be 100 characters or less")
	}
	if description != nil {
		trimmed := strings.TrimSpace(*description)
		if utf8.RuneCountInString(trimmed) > 500 {
			return nil, errors.New("description must be 500 characters or less")
		}
		*description = trimmed
	}

	memberIDs = slices.DeleteFunc(memberIDs, func(id uint) bool { return id == creatorID })
	people, err := s.checkNewMembers(creatorID, memberIDs, 1)
	if err != nil {
		return nil, err
	}

	room := &chatroommodel.ChatRoom{Name: &name, Description: description, Type: chatroommodel.ChatRoomTypeGroup}
	if err := s.assignRoomKey(room); err != nil {
		return nil, err
	}
	if err := s.roomRepo.Save(room); err != nil {
		return nil, err
	}
	if err := s.roomRepo.AddMember(room.RoomID, creatorID); err != nil {
		return nil, err
	}

	return room, s.roomRepo.AddMembersBulk(room.RoomID, people)
}

// checkNewMembers returns the people without doubles, and refuses anyone in a block with the
// person who adds them.
func (s *ChatRoomService) checkNewMembers(requesterID uint, userIDs []uint, already int) ([]uint, error) {
	people := slices.Clone(userIDs)
	slices.Sort(people)
	people = slices.Compact(people)
	if already+len(people) > maxGroupMembers {
		return nil, errors.New("group is full")
	}
	users, err := s.userRepo.FindByIDs(people)
	if err != nil {
		return nil, err
	}
	if len(users) != len(people) {
		return nil, errors.New("target user not found")
	}
	for _, id := range people {
		blocked, err := s.blockRepo.IsBlocked(requesterID, id)
		if err != nil {
			return nil, err
		}
		if blocked {
			return nil, errors.New("blocked")
		}
	}
	return people, nil
}

func (s *ChatRoomService) AddMemberToGroup(ctx context.Context, roomID, requesterID uint, newUserIDs []uint) (*chatroommodel.ChatRoom, []uint, error) {
	if len(newUserIDs) == 0 {
		return nil, []uint{}, errors.New("user_ids required")
	}
	if !s.roomRepo.IsMember(roomID, requesterID) {
		return nil, []uint{}, errors.New("forbidden")
	}
	room, err := s.roomRepo.FindByID(roomID)
	if err != nil {
		return nil, []uint{}, errors.New("chat room not found")
	}
	if room.Type != chatroommodel.ChatRoomTypeGroup {
		return nil, []uint{}, errors.New("room is not a group")
	}

	alreadyMembers := []uint{}
	toAdd := make([]uint, 0, len(newUserIDs))
	for _, id := range newUserIDs {
		if s.roomRepo.IsMember(roomID, id) {
			alreadyMembers = append(alreadyMembers, id)
		} else {
			toAdd = append(toAdd, id)
		}
	}
	toAdd, err = s.checkNewMembers(requesterID, toAdd, room.MemberCount)
	if err != nil {
		return nil, []uint{}, err
	}
	if err := s.roomRepo.AddMembersBulk(roomID, toAdd); err != nil {
		return nil, []uint{}, err
	}
	room, err = s.roomRepo.FindByID(roomID)
	if err != nil {
		return nil, []uint{}, err
	}
	return room, alreadyMembers, nil
}

func (s *ChatRoomService) UpdateGroup(ctx context.Context, roomID, requesterID uint, name string, description *string, avatarFile *multipart.FileHeader) error {
	if !s.roomRepo.IsMember(roomID, requesterID) {
		return errors.New("forbidden")
	}
	room, err := s.roomRepo.FindByID(roomID)
	if err != nil {
		return errors.New("chat room not found")
	}
	if room.Type != chatroommodel.ChatRoomTypeGroup {
		return errors.New("room is not a group")
	}
	trimmedName := strings.TrimSpace(name)
	if trimmedName == "" {
		return errors.New("name is required")
	}
	if utf8.RuneCountInString(trimmedName) > 100 {
		return errors.New("name must be 100 characters or less")
	}
	if description != nil {
		trimmed := strings.TrimSpace(*description)
		if utf8.RuneCountInString(trimmed) > 500 {
			return errors.New("description must be 500 characters or less")
		}
		*description = trimmed
	}

	var avatarURL *string
	if avatarFile != nil && s.storageUsecase != nil {
		objName, err := helper.UploadImage(ctx, s.storageUsecase, avatarFile, "group_avatar")
		if err != nil {
			return fmt.Errorf("avatar upload failed: %w", err)
		}
		url := s.storageUsecase.GetURL(objName)
		avatarURL = &url
	}

	return s.roomRepo.UpdateGroup(roomID, trimmedName, description, avatarURL)
}

func (s *ChatRoomService) LeaveGroup(ctx context.Context, roomID, userID uint) error {
	if !s.roomRepo.IsMember(roomID, userID) {
		return errors.New("forbidden")
	}
	room, err := s.roomRepo.FindByID(roomID)
	if err != nil {
		return errors.New("chat room not found")
	}
	if room.Type != chatroommodel.ChatRoomTypeGroup {
		return errors.New("room is not a group")
	}
	return s.roomRepo.RemoveMember(roomID, userID)
}

func (s *ChatRoomService) GetGroupMembers(ctx context.Context, roomID, requesterID uint) ([]chatroomsvciface.RoomParticipant, error) {
	if !s.roomRepo.IsMember(roomID, requesterID) {
		return nil, errors.New("forbidden")
	}
	room, err := s.roomRepo.FindByID(roomID)
	if err != nil {
		return nil, errors.New("chat room not found")
	}
	if room.Type != chatroommodel.ChatRoomTypeGroup {
		return nil, errors.New("room is not a group")
	}
	members, err := s.roomRepo.FindMembers(roomID, requesterID)
	if err != nil {
		return nil, err
	}
	result := make([]chatroomsvciface.RoomParticipant, 0, len(members))
	for _, m := range members {
		result = append(result, s.participant(m))
	}
	return result, nil
}

// checkOwner allows only the person who may manage the group.
func (s *ChatRoomService) checkOwner(roomID, userID uint) error {
	owner, err := s.roomRepo.OwnerID(roomID)
	if err != nil {
		return err
	}
	if owner != userID {
		return errors.New("forbidden")
	}
	return nil
}

func (s *ChatRoomService) RemoveMember(ctx context.Context, roomID, requesterID, userID uint) error {
	room, err := s.roomRepo.FindByID(roomID)
	if err != nil {
		return errors.New("chat room not found")
	}
	if room.Type != chatroommodel.ChatRoomTypeGroup || requesterID == userID {
		return errors.New("forbidden")
	}
	if err := s.checkOwner(roomID, requesterID); err != nil {
		return err
	}
	return s.roomRepo.RemoveMember(roomID, userID)
}

func (s *ChatRoomService) DeleteGroup(ctx context.Context, roomID, requesterID uint) error {
	if err := s.checkOwner(roomID, requesterID); err != nil {
		return err
	}
	room, err := s.roomRepo.FindByID(roomID)
	if err != nil {
		return errors.New("chat room not found")
	}
	if room.Type != chatroommodel.ChatRoomTypeGroup {
		return errors.New("room is not a group")
	}

	// Collect media object names before the rows are deleted; remove them from
	// object storage after the DB delete succeeds (storage has no rollback).
	var mediaObjects []string
	if s.storageUsecase != nil {
		mediaObjects, _ = s.roomRepo.MediaObjectNamesByRoom(roomID)
	}
	if err := s.roomRepo.DeleteGroup(roomID); err != nil {
		return err
	}
	for _, obj := range mediaObjects {
		if obj == "" {
			continue
		}
		if err := s.storageUsecase.Delete(ctx, obj); err != nil {
			log.Printf("chat media orphan on group %d delete: %s: %v", roomID, obj, err)
		}
	}
	return nil
}

func (s *ChatRoomService) TypingAudience(roomID, userID uint) []uint {
	members, err := s.roomRepo.MemberIDs(roomID)
	if err != nil || !slices.Contains(members, userID) {
		return nil
	}
	if blocked, err := s.roomRepo.IsPrivateRoomBlocked(roomID, userID); err != nil || blocked {
		return nil
	}
	return slices.DeleteFunc(members, func(id uint) bool { return id == userID })
}

func (s *ChatRoomService) MemberIDs(roomID uint) ([]uint, error) {
	return s.roomRepo.MemberIDs(roomID)
}

func (s *ChatRoomService) PrivatePartnerIDs(userID uint) ([]uint, error) {
	return s.roomRepo.PrivatePartnerIDs(userID)
}

func (s *ChatRoomService) UnreadRooms(userID uint) (unread, muted []uint, err error) {
	return s.roomRepo.UnreadRooms(userID)
}

func (s *ChatRoomService) ListRooms(userID uint, cursor string, limit int) ([]chatroomsvciface.ChatRoomWithParticipant, string, error) {
	rooms, next, err := s.roomRepo.ListForUser(userID, cursor, helper.NormalizeLimit(limit, 30))
	if err != nil {
		return nil, "", err
	}
	result := make([]chatroomsvciface.ChatRoomWithParticipant, len(rooms))
	for i := range rooms {
		result[i] = s.withParticipant(&rooms[i])
	}
	return result, next, nil
}

func (s *ChatRoomService) GetRoomForUser(roomID, viewingUserID uint) (*chatroomsvciface.ChatRoomWithParticipant, error) {
	room, err := s.roomRepo.FindForUser(roomID, viewingUserID)
	if err != nil {
		return nil, errors.New("chat room not found")
	}
	result := s.withParticipant(room)
	return &result, nil
}

func (s *ChatRoomService) participant(m chatroomrepoiface.ChatRoomMemberInfo) chatroomsvciface.RoomParticipant {
	avatarURL := ""
	if s.storageUsecase != nil && m.AvatarObjectName != "" {
		avatarURL = s.storageUsecase.GetURL(m.AvatarObjectName)
	}
	return chatroomsvciface.RoomParticipant{
		UserID: m.UserID, Username: m.Username, Name: m.Name, FacultyName: m.FacultyName, AvatarURL: avatarURL,
	}
}

func (s *ChatRoomService) withParticipant(r *chatroomrepoiface.RoomForUser) chatroomsvciface.ChatRoomWithParticipant {
	result := chatroomsvciface.ChatRoomWithParticipant{ChatRoom: r.Room, IsMuted: r.IsMuted, UnreadCount: r.UnreadCount, IsOwner: r.IsOwner, BlockedBy: r.BlockedBy}
	if r.OtherUser != nil {
		other := s.participant(*r.OtherUser)
		result.OtherUser = &other
	}
	if r.LastMessage != nil {
		s.decryptLastMessage(&r.Room, r.LastMessage)
		last := chatroomsvciface.LastMessage(*r.LastMessage)
		result.LastMessage = &last
	}
	return result
}

func (s *ChatRoomService) ToggleMute(ctx context.Context, roomID, userID uint) (bool, error) {
	if !s.roomRepo.IsMember(roomID, userID) {
		return false, errors.New("forbidden")
	}
	return s.roomRepo.ToggleMute(roomID, userID)
}

func (s *ChatRoomService) GetByID(roomID, userID uint) (*chatroommodel.ChatRoom, error) {
	room, err := s.roomRepo.FindByID(roomID)
	if err != nil {
		return nil, errors.New("chat room not found")
	}
	if !s.roomRepo.IsMember(roomID, userID) {
		return nil, errors.New("forbidden")
	}
	return room, nil
}

func (s *ChatRoomService) assignRoomKey(room *chatroommodel.ChatRoom) error {
	masterKey, err := helper.ChatMasterKeyFromEnv("CHAT_MASTER_KEY")
	if err != nil {
		return err
	}
	roomKey, err := helper.ChatGenerateKey()
	if err != nil {
		return err
	}
	encryptedKey, err := helper.ChatEncrypt(roomKey, masterKey)
	if err != nil {
		return err
	}
	room.EncryptedKey = &encryptedKey
	return nil
}

func (s *ChatRoomService) roomKey(room *chatroommodel.ChatRoom) ([]byte, error) {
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

func (s *ChatRoomService) decryptLastMessage(room *chatroommodel.ChatRoom, message *chatroomrepoiface.LastMessageInfo) {
	if room == nil || message == nil || message.Message == nil || strings.TrimSpace(*message.Message) == "" {
		return
	}
	roomKey, err := s.roomKey(room)
	if err != nil {
		return
	}
	plaintext, err := helper.ChatDecrypt(*message.Message, roomKey)
	if err != nil {
		return
	}
	value := string(plaintext)
	message.Message = &value
}
