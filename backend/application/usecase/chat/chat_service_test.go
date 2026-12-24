package chatuc_test

import (
	"context"
	"fmt"
	"testing"

	chatuc "github.com/sunibgram/application/usecase/chat"
	chatroommodel "github.com/sunibgram/domain/model/chat_room"
	chatrepo "github.com/sunibgram/infrastructure/repository/chat"
	chatroomrepo "github.com/sunibgram/infrastructure/repository/chat_room"
	"github.com/sunibgram/infrastructure/testdb"
)

// A block or a removal ends every way to put text in front of the others.
func TestNobodyWritesAfterABlockOrRemoval(t *testing.T) {
	t.Setenv("CHAT_MASTER_KEY", "0123456789abcdef0123456789abcdef")
	db, c := testdb.Open(t)
	ctx := context.Background()
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	for id := 1; id <= 3; id++ {
		must(db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (?, 'x', ?, ?, 'x', 1)", id, fmt.Sprintf("u%d", id), fmt.Sprintf("u%d@test", id)).Error)
	}
	rooms := chatroomrepo.NewChatRoomRepository(db, db, c)
	chats := chatuc.NewChatService(chatrepo.NewChatRepository(db, db), rooms, nil)
	private, err := rooms.SavePrivate(&chatroommodel.ChatRoom{Type: chatroommodel.ChatRoomTypePrivate}, 1, 2)
	must(err)
	group := &chatroommodel.ChatRoom{Type: chatroommodel.ChatRoomTypeGroup}
	must(rooms.Save(group))
	must(rooms.AddMembersBulk(group.RoomID, []uint{1, 2}))

	send := func(room uint) uint {
		t.Helper()
		text := "hello"
		chat, err := chats.Send(ctx, room, 1, &text, nil, nil, nil)
		must(err)
		return chat.ChatID
	}
	inPrivate, inGroup := send(private.RoomID), send(group.RoomID)
	must(chats.UpdateMessage(ctx, inPrivate, 1, "changed"))
	if err := chats.UpdateMessage(ctx, inPrivate, 2, "not mine"); err == nil {
		t.Error("somebody edited the message of another person")
	}
	text := "x"
	if _, err := chats.Send(ctx, group.RoomID, 3, &text, nil, nil, nil); err == nil {
		t.Error("a stranger wrote in a group")
	}
	if _, err := chats.GetMessages(group.RoomID, 3, "", 10); err == nil {
		t.Error("a stranger read a group")
	}

	must(db.Exec("INSERT INTO user_blocks (blocker_id, blocked_id, created_at) VALUES (2, 1, now())").Error)
	must(rooms.RemoveMember(group.RoomID, 1))
	for name, room := range map[string][2]uint{"blocked": {private.RoomID, inPrivate}, "removed": {group.RoomID, inGroup}} {
		if _, err := chats.Send(ctx, room[0], 1, &text, nil, nil, nil); err == nil {
			t.Errorf("%s: could still send", name)
		}
		if err := chats.UpdateMessage(ctx, room[1], 1, "again"); err == nil {
			t.Errorf("%s: could still write through an old message", name)
		}
		if err := chats.Unsend(ctx, room[1], 1); err != nil {
			t.Errorf("%s: could not take back their own words: %v", name, err)
		}
	}
}
