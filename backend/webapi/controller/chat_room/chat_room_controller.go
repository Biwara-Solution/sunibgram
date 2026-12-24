package chatroomctrl

import (
	"log"
	"mime/multipart"

	"github.com/gofiber/fiber/v2"

	chatroommodel "github.com/sunibgram/domain/model/chat_room"
	chatroomsvciface "github.com/sunibgram/domain/service/chat_room"
	sockethubsvciface "github.com/sunibgram/domain/service/socket_hub"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	dtoutils "github.com/sunibgram/webapi/dto/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	chatdto "github.com/sunibgram/webapi/dto/chat"
	threaddto "github.com/sunibgram/webapi/dto/thread"
)

type ChatRoomController struct {
	chatRoomService chatroomsvciface.IChatRoomService
	hub             sockethubsvciface.IHub
}

func NewChatRoomController(chatRoomService chatroomsvciface.IChatRoomService, hub sockethubsvciface.IHub) *ChatRoomController {
	return &ChatRoomController{chatRoomService: chatRoomService, hub: hub}
}

// roomChanged tells the members to load the room again.
func (c *ChatRoomController) roomChanged(roomID uint) {
	members, err := c.chatRoomService.MemberIDs(roomID)
	if err != nil {
		log.Printf("room %d: members not told about a change: %v", roomID, err)
		return
	}
	c.hub.Send(members, "room:changed", fiber.Map{"room_id": roomID})
}

func (c *ChatRoomController) CreatePrivate(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	var req chatdto.CreatePrivateChatRoomRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid payload"})
	}

	room, err := c.chatRoomService.CreatePrivate(ctx.UserContext(), claims.UserID, req.TargetUserID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusCreated).JSON(fiber.Map{"room_id": room.RoomID})
}

func (c *ChatRoomController) CreateGroup(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	var req chatdto.CreateGroupChatRoomRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid payload"})
	}

	room, err := c.chatRoomService.CreateGroup(ctx.UserContext(), claims.UserID, req.Name, req.Description, req.MemberIDs)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	c.roomChanged(room.RoomID)

	return ctx.Status(fiber.StatusCreated).JSON(fiber.Map{"room_id": room.RoomID})
}

func (c *ChatRoomController) AddMember(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "chat room")
	if !ok {
		return nil
	}

	var req chatdto.AddGroupMemberRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid payload"})
	}

	_, alreadyMembers, err := c.chatRoomService.AddMemberToGroup(ctx.UserContext(), id, claims.UserID, req.UserIDs)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	if alreadyMembers == nil {
		alreadyMembers = []uint{}
	}

	c.roomChanged(id)

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{
		"message":         "members added successfully",
		"already_members": alreadyMembers,
	})
}

// UpdateGroup accepts multipart/form-data so an avatar image can be uploaded alongside the name/description.
func (c *ChatRoomController) UpdateGroup(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "chat room")
	if !ok {
		return nil
	}

	name := ctx.FormValue("name")
	descStr := ctrlshared.FormText(ctx, "description")
	var description *string
	if descStr != "" {
		description = &descStr
	}

	var avatarFile *multipart.FileHeader
	if f, err := ctx.FormFile("avatar"); err == nil {
		avatarFile = f
	}

	if err := c.chatRoomService.UpdateGroup(ctx.UserContext(), id, claims.UserID, name, description, avatarFile); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	c.roomChanged(id)
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "group updated successfully"})
}

func (c *ChatRoomController) GetMembers(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "chat room")
	if !ok {
		return nil
	}

	members, err := c.chatRoomService.GetGroupMembers(ctx.UserContext(), id, claims.UserID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	data := make([]chatdto.GroupMemberResponse, len(members))
	for i, m := range members {
		data[i] = chatdto.GroupMemberResponse{
			UserID:      m.UserID,
			Username:    m.Username,
			Name:        m.Name,
			FacultyName: m.FacultyName,
			AvatarURL:   m.AvatarURL,
		}
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"data": data})
}

func (c *ChatRoomController) LeaveGroup(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "chat room")
	if !ok {
		return nil
	}

	if err := c.chatRoomService.LeaveGroup(ctx.UserContext(), id, claims.UserID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	c.hub.Send([]uint{claims.UserID}, "room:removed", fiber.Map{"room_id": id})
	c.roomChanged(id)
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "left group successfully"})
}

func (c *ChatRoomController) RemoveMember(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	id, ok := ctrlshared.ParseIDParam(ctx, "id", "chat room")
	if !ok {
		return nil
	}
	userID, ok := ctrlshared.ParseIDParam(ctx, "user_id", "user")
	if !ok {
		return nil
	}
	if err := c.chatRoomService.RemoveMember(ctx.UserContext(), id, claims.UserID, userID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	c.hub.Send([]uint{userID}, "room:removed", fiber.Map{"room_id": id})
	c.roomChanged(id)
	return ctx.JSON(fiber.Map{"message": "member removed successfully"})
}

func (c *ChatRoomController) DeleteGroup(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "chat room")
	if !ok {
		return nil
	}

	members, err := c.chatRoomService.MemberIDs(id)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	if err := c.chatRoomService.DeleteGroup(ctx.UserContext(), id, claims.UserID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	c.hub.Send(members, "room:removed", fiber.Map{"room_id": id})

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "group deleted successfully"})
}

func (c *ChatRoomController) GetMyRooms(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	cursor, limit := ctrlshared.ParseCursor(ctx)

	rooms, next, err := c.chatRoomService.ListRooms(claims.UserID, cursor, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	data := make([]chatdto.ChatRoomResponse, len(rooms))
	for i := range rooms {
		data[i] = toChatRoomResponseWithParticipant(&rooms[i])
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{
		"data": data,
		"meta": threaddto.PostListMeta{NextCursor: next},
	})
}

// GetUnread is what the Messages badge needs.
func (c *ChatRoomController) GetUnread(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	unread, muted, err := c.chatRoomService.UnreadRooms(claims.UserID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(chatdto.UnreadRoomsResponse{Unread: unread, Muted: muted})
}

func (c *ChatRoomController) GetByID(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "chat room")
	if !ok {
		return nil
	}

	room, err := c.chatRoomService.GetRoomForUser(id, claims.UserID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(toChatRoomResponseWithParticipant(room))
}

func toChatRoomResponse(room *chatroommodel.ChatRoom) chatdto.ChatRoomResponse {
	return chatdto.ChatRoomResponse{
		RoomID:      room.RoomID,
		Name:        room.Name,
		Description: room.Description,
		AvatarURL:   room.AvatarURL,
		Type:        string(room.Type),
		MemberCount: room.MemberCount,
		CreatedAt:   dtoutils.Wrap(room.CreatedAt),
		UpdatedAt:   dtoutils.Wrap(room.UpdatedAt),
	}
}

func toChatRoomResponseWithParticipant(room *chatroomsvciface.ChatRoomWithParticipant) chatdto.ChatRoomResponse {
	resp := toChatRoomResponse(&room.ChatRoom)
	resp.IsMuted = room.IsMuted
	resp.UnreadCount = room.UnreadCount
	resp.IsOwner = room.IsOwner
	resp.BlockedBy = room.BlockedBy
	if room.OtherUser != nil {
		var avatarURL *string
		if room.OtherUser.AvatarURL != "" {
			avatarURL = &room.OtherUser.AvatarURL
		}
		resp.OtherUser = &chatdto.ChatRoomParticipant{
			UserID:      room.OtherUser.UserID,
			Username:    room.OtherUser.Username,
			Name:        room.OtherUser.Name,
			FacultyName: room.OtherUser.FacultyName,
			AvatarURL:   avatarURL,
		}
	}
	if room.LastMessage != nil {
		resp.LastMessage = &chatdto.LastMessagePreview{
			ChatID:         room.LastMessage.ChatID,
			SenderID:       room.LastMessage.SenderID,
			Message:        room.LastMessage.Message,
			GifURL:         room.LastMessage.GifURL,
			MediaType:      room.LastMessage.MediaType,
			SharedPost:     room.LastMessage.SharedPost,
			SenderUsername: room.LastMessage.SenderUsername,
			CreatedAt:      dtoutils.Wrap(room.LastMessage.CreatedAt),
		}
	}
	return resp
}

func (c *ChatRoomController) ToggleMute(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	id, ok := ctrlshared.ParseIDParam(ctx, "id", "chat room")
	if !ok {
		return nil
	}
	isMuted, err := c.chatRoomService.ToggleMute(ctx.UserContext(), id, claims.UserID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"is_muted": isMuted})
}
