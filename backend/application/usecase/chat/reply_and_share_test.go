package chatuc_test

import (
	"context"
	"testing"

	chatuc "github.com/sunibgram/application/usecase/chat"
	chatroommodel "github.com/sunibgram/domain/model/chat_room"
	chatrepo "github.com/sunibgram/infrastructure/repository/chat"
	chatroomrepo "github.com/sunibgram/infrastructure/repository/chat_room"
	threadrepo "github.com/sunibgram/infrastructure/repository/thread"
	"github.com/sunibgram/infrastructure/testdb"
)

// 3 has a private account. 1 follows 3, 2 does not.
func TestAMessageShowsNothingFromElsewhere(t *testing.T) {
	t.Setenv("CHAT_MASTER_KEY", "0123456789abcdef0123456789abcdef")
	db, c := testdb.Open(t)
	ctx := context.Background()
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	for _, sql := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 3) i",
		"INSERT INTO user_settings (user_id, is_private) VALUES (3, true)",
		"INSERT INTO user_relationships (follower_id, following_id) VALUES (1, 3)",
		"INSERT INTO threads (thread_id, user_id, content) VALUES (10, 3, 'for my followers')",
	} {
		must(db.Exec(sql).Error)
	}
	rooms := chatroomrepo.NewChatRoomRepository(db, db, c)
	chats := chatuc.NewChatService(chatrepo.NewChatRepository(db, db), rooms, threadrepo.NewThreadRepository(db, db, c))
	private := func(a, b uint) uint {
		t.Helper()
		room, err := rooms.SavePrivate(&chatroommodel.ChatRoom{Type: chatroommodel.ChatRoomTypePrivate}, a, b)
		must(err)
		return room.RoomID
	}
	ours, other := private(1, 2), private(1, 3)

	text, post := "look", uint(10)
	elsewhere, err := chats.Send(ctx, other, 3, &text, nil, nil, nil)
	must(err)
	// 2 is not in that room, so a reply would hand them its text.
	if _, err := chats.Send(ctx, ours, 2, &text, nil, &elsewhere.ChatID, nil); err == nil {
		t.Error("answered a message of another room")
	}

	_, err = chats.Send(ctx, ours, 1, nil, nil, nil, &post)
	must(err)
	for reader, want := range map[uint]bool{1: true, 2: false} {
		page, err := chats.GetMessages(ours, reader, "", 10)
		must(err)
		if len(page.Chats) != 1 || (page.Chats[0].SharedThread != nil) != want {
			t.Errorf("person %d sees the shared post: want %v, got %+v", reader, want, page.Chats)
		}
	}
}
