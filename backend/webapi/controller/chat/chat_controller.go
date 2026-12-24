package chatctrl

import (
	"context"
	"log"
	"mime/multipart"
	"net/url"
	"strconv"
	"strings"
	"time"

	"github.com/gofiber/fiber/v2"

	chatmodel "github.com/sunibgram/domain/model/chat"
	chatmediamodel "github.com/sunibgram/domain/model/chat_media"
	chatreactionmodel "github.com/sunibgram/domain/model/chat_reaction"
	chatsvciface "github.com/sunibgram/domain/service/chat"
	chatmediasvciface "github.com/sunibgram/domain/service/chat_media"
	chatreactionsvciface "github.com/sunibgram/domain/service/chat_reaction"
	chatroomsvciface "github.com/sunibgram/domain/service/chat_room"
	sockethubsvciface "github.com/sunibgram/domain/service/socket_hub"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	dtoutils "github.com/sunibgram/webapi/dto/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	chatdto "github.com/sunibgram/webapi/dto/chat"
)

type ChatController struct {
	chatService         chatsvciface.IChatService
	chatMediaService    chatmediasvciface.IChatMediaService
	chatReactionService chatreactionsvciface.IChatReactionService
	rooms               chatroomsvciface.IChatRoomService
	hub                 sockethubsvciface.IHub
}

func NewChatController(chatService chatsvciface.IChatService, chatMediaService chatmediasvciface.IChatMediaService, chatReactionService chatreactionsvciface.IChatReactionService, rooms chatroomsvciface.IChatRoomService, hub sockethubsvciface.IHub) *ChatController {
	return &ChatController{chatService: chatService, chatMediaService: chatMediaService, chatReactionService: chatReactionService, rooms: rooms, hub: hub}
}

func (c *ChatController) Send(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	roomID, ok := ctrlshared.ParseIDParam(ctx, "room_id", "chat room")
	if !ok {
		return nil
	}

	var message *string
	if raw := strings.TrimSpace(ctrlshared.FormText(ctx, "message")); raw != "" {
		message = &raw
	}

	var gifURL *string
	if raw := strings.TrimSpace(ctx.FormValue("gif_url")); raw != "" {
		if err := chatmodel.ValidateGifURL(raw); err != nil {
			return ctrlshared.HandleServiceError(ctx, err)
		}
		gifURL = &raw
	}

	var replyToID *uint
	if raw := strings.TrimSpace(ctx.FormValue("reply_to_id")); raw != "" {
		parsed, err := strconv.ParseUint(raw, 10, 64)
		if err == nil && parsed > 0 {
			rid := uint(parsed)
			replyToID = &rid
		}
	}

	var files []*multipart.FileHeader
	form, _ := ctx.MultipartForm()
	if form != nil {
		files = form.File["files"]
	}
	if message == nil && gifURL == nil && len(files) == 0 {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "message or media is required"})
	}

	var media []chatmediamodel.ChatMedia
	if len(files) > 0 {
		var err error
		if media, err = c.chatMediaService.Upload(ctx.UserContext(), files); err != nil {
			return ctrlshared.HandleServiceError(ctx, err)
		}
	}
	chat, err := c.chatService.Send(ctx.UserContext(), roomID, claims.UserID, message, gifURL, replyToID, nil, media...)
	if err != nil {
		c.chatMediaService.Drop(ctx.UserContext(), media)
		return ctrlshared.HandleServiceError(ctx, err)
	}

	sent := c.toChatResponse(ctx.UserContext(), chat, media, nil)
	c.broadcastRoom(chat.RoomID, "message:new", sent)

	return ctx.Status(fiber.StatusCreated).JSON(fiber.Map{"data": sent})
}

func (c *ChatController) GetMessages(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	roomID, ok := ctrlshared.ParseIDParam(ctx, "room_id", "chat room")
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.chatService.GetMessages(roomID, claims.UserID, cursor, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	mediaByChat := c.loadMediaByChat(page.Chats)
	reactionsByChat := c.loadReactionsByChat(page.Chats)
	data := make([]chatdto.ChatResponse, len(page.Chats))
	for i := range page.Chats {
		chat := &page.Chats[i]
		data[i] = c.toChatResponse(ctx.UserContext(), chat, mediaByChat[chat.ChatID], reactionsByChat[chat.ChatID])
	}
	meta := chatdto.MessagesMeta{ReadUpTo: page.ReadUpTo, NextCursor: page.NextCursor}
	if page.ReadAt != nil {
		at := dtoutils.Wrap(*page.ReadAt)
		meta.ReadAt = &at
	}
	return ctx.JSON(chatdto.MessagesResponse{Data: data, Meta: meta})
}

func (c *ChatController) Unsend(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "chat")
	if !ok {
		return nil
	}

	chat, err := c.chatService.GetByID(ctx.UserContext(), id)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	if err := c.chatService.Unsend(ctx.UserContext(), id, claims.UserID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	c.broadcastRoom(chat.RoomID, "message:deleted", fiber.Map{
		"chat_id":    chat.ChatID,
		"room_id":    chat.RoomID,
		"sender_id":  chat.SenderID,
		"deleted_by": claims.UserID,
	})

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "chat unsent successfully"})
}

func (c *ChatController) EditMessage(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "chat")
	if !ok {
		return nil
	}

	var req chatdto.EditMessageRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}

	chat, err := c.chatService.GetByID(ctx.UserContext(), id)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	if err := c.chatService.UpdateMessage(ctx.UserContext(), id, claims.UserID, req.Message); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	c.broadcastRoom(chat.RoomID, "message:edited", fiber.Map{
		"chat_id":   chat.ChatID,
		"room_id":   chat.RoomID,
		"sender_id": chat.SenderID,
		"message":   strings.TrimSpace(req.Message),
		"is_edited": true,
	})

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "chat updated successfully"})
}

func (c *ChatController) MarkRead(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	var req chatdto.MarkReadRequest
	if err := ctx.BodyParser(&req); err != nil || req.RoomID == 0 || req.ChatID == 0 {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}
	readUpTo, changed, moved, err := c.chatService.MarkRead(req.RoomID, claims.UserID, req.ChatID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	if changed {
		read := fiber.Map{
			"room_id":    req.RoomID,
			"read_by":    claims.UserID,
			"read_up_to": readUpTo,
			"read_at":    dtoutils.Wrap(time.Now()),
		}
		if moved {
			c.broadcastRoom(req.RoomID, "message:read", read)
		} else {
			// Only for the other devices of the reader. In a group it is no news for the rest.
			c.hub.Send([]uint{claims.UserID}, "message:read", read)
		}
	}
	return ctx.SendStatus(fiber.StatusNoContent)
}

func (c *ChatController) AddReaction(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	chatID, ok := ctrlshared.ParseIDParam(ctx, "id", "chat")
	if !ok {
		return nil
	}

	var req chatdto.AddReactionRequest
	if err := ctx.BodyParser(&req); err != nil || strings.TrimSpace(req.Emoji) == "" {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "emoji is required"})
	}

	chat, err := c.chatReactionService.Add(ctx.UserContext(), chatID, claims.UserID, req.Emoji)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	c.broadcastRoom(chat.RoomID, "message:reaction:added", fiber.Map{
		"chat_id": chatID,
		"room_id": chat.RoomID,
		"user_id": claims.UserID,
		"emoji":   req.Emoji,
	})

	return ctx.Status(fiber.StatusCreated).JSON(fiber.Map{"message": "reaction added successfully"})
}

func (c *ChatController) RemoveReaction(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	chatID, ok := ctrlshared.ParseIDParam(ctx, "id", "chat")
	if !ok {
		return nil
	}

	// Fiber decodes path params, but PathUnescape handles any double-encoded edge cases
	emoji, _ := url.PathUnescape(ctx.Params("emoji"))
	if strings.TrimSpace(emoji) == "" {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "emoji is required"})
	}

	chat, err := c.chatReactionService.Remove(ctx.UserContext(), chatID, claims.UserID, emoji)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	c.broadcastRoom(chat.RoomID, "message:reaction:removed", fiber.Map{
		"chat_id": chatID,
		"room_id": chat.RoomID,
		"user_id": claims.UserID,
		"emoji":   emoji,
	})

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "reaction removed successfully"})
}

func (c *ChatController) broadcastRoom(roomID uint, event string, payload any) {
	members, err := c.rooms.MemberIDs(roomID)
	if err != nil {
		log.Printf("live event %s not sent to room %d: %v", event, roomID, err)
		return
	}
	c.hub.Send(members, event, payload)
}

// shownIDs leaves out deleted messages, so their files and reactions are never sent.
func shownIDs(chats []chatmodel.Chat) []uint {
	ids := make([]uint, 0, len(chats))
	for i := range chats {
		if chats[i].DeletedAt == nil {
			ids = append(ids, chats[i].ChatID)
		}
	}
	return ids
}

func (c *ChatController) loadMediaByChat(chats []chatmodel.Chat) map[uint][]chatmediamodel.ChatMedia {
	ids := shownIDs(chats)
	allMedia, _ := c.chatMediaService.GetByChatIDs(ids)
	byChat := make(map[uint][]chatmediamodel.ChatMedia, len(ids))
	for _, m := range allMedia {
		byChat[m.ChatID] = append(byChat[m.ChatID], m)
	}
	return byChat
}

func (c *ChatController) loadReactionsByChat(chats []chatmodel.Chat) map[uint][]chatreactionmodel.ChatReaction {
	ids := shownIDs(chats)
	allReactions, _ := c.chatReactionService.GetByChatIDs(ids)
	byChat := make(map[uint][]chatreactionmodel.ChatReaction, len(ids))
	for _, r := range allReactions {
		byChat[r.ChatID] = append(byChat[r.ChatID], r)
	}
	return byChat
}

func (c *ChatController) toChatResponse(ctx context.Context, chat *chatmodel.Chat, media []chatmediamodel.ChatMedia, reactions []chatreactionmodel.ChatReaction) chatdto.ChatResponse {
	var deletedAt *dtoutils.FormattedTime
	if chat.DeletedAt != nil {
		wrapped := dtoutils.Wrap(*chat.DeletedAt)
		deletedAt = &wrapped
	}
	var editedAt *dtoutils.FormattedTime
	if chat.EditedAt != nil {
		wrapped := dtoutils.Wrap(*chat.EditedAt)
		editedAt = &wrapped
	}

	var replyTo *chatdto.ChatReplyResponse
	if chat.ReplyTo != nil {
		replyTo = &chatdto.ChatReplyResponse{
			ChatID: chat.ReplyTo.ChatID,
			Sender: chatdto.ChatSender{
				ID:       chat.ReplyTo.SenderID,
				Username: chat.ReplyTo.Sender.UserName,
			},
			Deleted: chat.ReplyTo.DeletedAt != nil,
		}
		if !replyTo.Deleted {
			replyTo.Message, replyTo.GifURL = chat.ReplyTo.Message, chat.ReplyTo.GifURL
		}
	}

	sharedThread := buildSharedThreadEmbed(chat)

	return chatdto.ChatResponse{
		ChatID: chat.ChatID,
		RoomID: chat.RoomID,
		Sender: chatdto.ChatSender{
			ID:       chat.SenderID,
			Username: chat.Sender.UserName,
		},
		ReplyTo:      replyTo,
		Message:      chat.Message,
		GifURL:       chat.GifURL,
		SharedThread: sharedThread,
		Media:        c.toChatMediaResponses(ctx, media),
		Reactions:    groupReactions(reactions),
		IsEdited:     chat.IsEdited,
		EditedAt:     editedAt,
		DeletedAt:    deletedAt,
		CreatedAt:    dtoutils.Wrap(chat.CreatedAt),
	}
}

func buildSharedThreadEmbed(chat *chatmodel.Chat) *chatdto.SharedThreadEmbed {
	if chat.SharedThreadID == nil {
		return nil
	}
	if chat.SharedThread == nil {
		return &chatdto.SharedThreadEmbed{ThreadID: *chat.SharedThreadID, Deleted: true}
	}
	thread := chat.SharedThread
	content := thread.Content
	if letters := []rune(content); len(letters) > 280 {
		content = string(letters[:280]) + "…"
	}
	author := &chatdto.SharedThreadAuthor{
		UserID:   thread.User.UserID,
		Username: thread.User.UserName,
		Name:     thread.User.Name,
	}
	var communityName *string
	if thread.Community != nil && thread.Community.Name != "" {
		name := thread.Community.Name
		communityName = &name
	}
	createdAt := dtoutils.Wrap(thread.CreatedAt)
	return &chatdto.SharedThreadEmbed{
		ThreadID:      thread.ThreadID,
		Content:       content,
		Author:        author,
		CommunityName: communityName,
		CreatedAt:     &createdAt,
		IsDayPost:     thread.IsDayPost(),
	}
}

func (c *ChatController) toChatMediaResponses(ctx context.Context, media []chatmediamodel.ChatMedia) []chatdto.ChatMediaResponse {
	out := make([]chatdto.ChatMediaResponse, len(media))
	for i := range media {
		u, err := c.chatMediaService.GeneratePresignedURL(ctx, media[i].ObjectName)
		if err != nil {
			log.Printf("presign error object=%s: %v", media[i].ObjectName, err)
		}
		small, err := c.chatMediaService.SmallPresignedURL(ctx, media[i].ObjectName)
		if err != nil {
			small = u
		}
		out[i] = chatdto.ChatMediaResponse{
			MediaID:   media[i].MediaID,
			URL:       u,
			SmallURL:  small,
			MediaType: media[i].MediaType,
			FileSize:  media[i].FileSize,
		}
	}
	return out
}

func groupReactions(reactions []chatreactionmodel.ChatReaction) []chatdto.ChatReactionSummary {
	if len(reactions) == 0 {
		return []chatdto.ChatReactionSummary{}
	}
	// In the order the emoji came, so the line under a message does not change on its own.
	summaries := []chatdto.ChatReactionSummary{}
	at := map[string]int{}
	for _, r := range reactions {
		i, seen := at[r.Emoji]
		if !seen {
			i = len(summaries)
			at[r.Emoji] = i
			summaries = append(summaries, chatdto.ChatReactionSummary{Emoji: r.Emoji})
		}
		summaries[i].Count++
		summaries[i].UserIDs = append(summaries[i].UserIDs, r.UserID)
	}
	return summaries
}
