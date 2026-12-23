package chatroomrepo_test

import (
	"fmt"
	"slices"
	"sync"
	"testing"

	chatmodel "github.com/sunibgram/domain/model/chat"
	chatroommodel "github.com/sunibgram/domain/model/chat_room"
	chatrepo "github.com/sunibgram/infrastructure/repository/chat"
	chatroomrepo "github.com/sunibgram/infrastructure/repository/chat_room"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestRoomsAndReadPositions(t *testing.T) {
	db, c := testdb.Open(t)
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	for id := 1; id <= 4; id++ {
		must(db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (?, 'x', ?, ?, 'x', 1)", id, fmt.Sprintf("u%d", id), fmt.Sprintf("u%d@binus.ac.id", id)).Error)
	}
	rooms := chatroomrepo.NewChatRoomRepository(db, db, c)
	chats := chatrepo.NewChatRepository(db, db)

	// Both people open the same chat at the same moment.
	ids := make([]uint, 8)
	var wg sync.WaitGroup
	for i := range ids {
		wg.Add(1)
		go func() {
			defer wg.Done()
			a, b := uint(1), uint(2)
			if i%2 == 1 {
				a, b = b, a
			}
			if room, err := rooms.SavePrivate(&chatroommodel.ChatRoom{Type: chatroommodel.ChatRoomTypePrivate}, a, b); err == nil {
				ids[i] = room.RoomID
			}
		}()
	}
	wg.Wait()
	private := ids[0]
	for _, id := range ids {
		if id == 0 || id != private {
			t.Fatalf("one private room per pair, got %v", ids)
		}
	}

	name := "Study group"
	group := &chatroommodel.ChatRoom{Type: chatroommodel.ChatRoomTypeGroup, Name: &name}
	must(rooms.Save(group))
	must(rooms.AddMembersBulk(group.RoomID, []uint{1, 2, 3}))

	send := func(room, sender uint) uint {
		t.Helper()
		text := "hi"
		chat := &chatmodel.Chat{RoomID: room, SenderID: sender, Message: &text}
		must(chats.Save(chat))
		return chat.ChatID
	}
	first := send(group.RoomID, 1)
	second := send(group.RoomID, 1)
	send(private, 2)

	unread := func(user uint) map[uint]int {
		t.Helper()
		list, _, err := rooms.ListForUser(user, "", 10)
		must(err)
		out := map[uint]int{}
		for _, room := range list {
			out[room.Room.RoomID] = room.UnreadCount
		}
		return out
	}
	if got := unread(1); got[group.RoomID] != 0 || got[private] != 1 {
		t.Errorf("own messages are read, the other person's is not: %v", got)
	}
	if got := unread(3); got[group.RoomID] != 2 {
		t.Errorf("group unread for 3: %v", got)
	}

	badge := func(user uint) string {
		t.Helper()
		unread, muted, err := rooms.UnreadRooms(user)
		must(err)
		return fmt.Sprint(unread, muted)
	}
	if got, want := badge(1), fmt.Sprint([]uint{private}, []uint{}); got != want {
		t.Errorf("badge for 1: %s, want %s", got, want)
	}
	if _, err := rooms.ToggleMute(group.RoomID, 3); err != nil {
		t.Fatal(err)
	}
	if got, want := badge(3), fmt.Sprint([]uint{group.RoomID}, []uint{group.RoomID}); got != want {
		t.Errorf("badge for 3: %s, want %s", got, want)
	}
	if ids, err := rooms.PrivatePartnerIDs(1); err != nil || fmt.Sprint(ids) != "[2]" {
		t.Errorf("private partners of 1: %v %v", ids, err)
	}

	// The group is read as far as its slowest member.
	upTo := func() uint {
		t.Helper()
		id, err := rooms.ReadUpTo(group.RoomID)
		must(err)
		return id
	}
	mark := func(user, chat uint) bool {
		t.Helper()
		changed, err := rooms.MarkRead(group.RoomID, user, chat)
		must(err)
		return changed
	}
	mark(2, second)
	if mark(3, first); upTo() != first {
		t.Errorf("read up to %d, want %d", upTo(), first)
	}
	if mark(2, first) {
		t.Error("reading an older message must not move the position back")
	}
	if mark(3, second+100) || mark(3, send(private, 1)) {
		t.Error("only a message of this room can be marked")
	}

	// Someone who joins later has nothing unread.
	must(rooms.AddMember(group.RoomID, 4))
	if got := unread(4); got[group.RoomID] != 0 {
		t.Errorf("unread for a new member: %v", got)
	}

	// Pages: most recent first, no room twice.
	page, next, err := rooms.ListForUser(1, "", 1)
	must(err)
	if len(page) != 1 || page[0].Room.RoomID != private || page[0].OtherUser == nil || page[0].OtherUser.UserID != 2 || page[0].LastMessage == nil {
		t.Fatalf("first page: %+v", page)
	}
	page, next, err = rooms.ListForUser(1, next, 1)
	must(err)
	if len(page) != 1 || page[0].Room.RoomID != group.RoomID || page[0].OtherUser != nil || next != "" {
		t.Fatalf("second page: %+v next %q", page, next)
	}
	if _, _, err := rooms.ListForUser(1, "nonsense", 1); err == nil {
		t.Error("a broken cursor must be refused")
	}

	// A block hides the private room and closes it for both, and hides the person in the group.
	must(db.Exec("INSERT INTO user_blocks (blocker_id, blocked_id) VALUES (2, 1)").Error)
	for _, user := range []uint{1, 2} {
		if _, seen := unread(user)[private]; seen {
			t.Errorf("user %d still sees the private room", user)
		}
		if unread, _, err := rooms.UnreadRooms(user); err != nil || slices.Contains(unread, private) {
			t.Errorf("user %d: a blocked chat still counts as unread: %v %v", user, unread, err)
		}
		if blocked, err := rooms.IsPrivateRoomBlocked(private, user); err != nil || !blocked {
			t.Errorf("user %d: blocked=%v err=%v", user, blocked, err)
		}
	}
	if blocked, _ := rooms.IsPrivateRoomBlocked(group.RoomID, 1); blocked {
		t.Error("a group is never blocked")
	}
	members, err := rooms.FindMembers(group.RoomID, 1)
	must(err)
	if len(members) != 3 {
		t.Errorf("members seen by 1: %+v", members)
	}

	must(rooms.DeleteGroup(group.RoomID))
	var left int64
	must(db.Raw("SELECT count(*) FROM chats WHERE room_id = ?", group.RoomID).Scan(&left).Error)
	if left != 0 {
		t.Errorf("%d messages left after deleting the group", left)
	}
}

func TestMessagePages(t *testing.T) {
	db, c := testdb.Open(t)
	for id := 1; id <= 2; id++ {
		if err := db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (?, 'x', ?, ?, 'x', 1)", id, fmt.Sprintf("u%d", id), fmt.Sprintf("u%d@binus.ac.id", id)).Error; err != nil {
			t.Fatal(err)
		}
	}
	room, err := chatroomrepo.NewChatRoomRepository(db, db, c).SavePrivate(&chatroommodel.ChatRoom{Type: chatroommodel.ChatRoomTypePrivate}, 1, 2)
	if err != nil {
		t.Fatal(err)
	}
	chats := chatrepo.NewChatRepository(db, db)
	var sent []uint
	for range 5 {
		text := "hi"
		chat := &chatmodel.Chat{RoomID: room.RoomID, SenderID: 1, Message: &text}
		if err := chats.Save(chat); err != nil {
			t.Fatal(err)
		}
		sent = append(sent, chat.ChatID)
	}
	if err := chats.SoftDelete(sent[2]); err != nil {
		t.Fatal(err)
	}
	var got []uint
	before := uint(0)
	for {
		page, err := chats.FindByRoomID(room.RoomID, before, 2)
		if err != nil {
			t.Fatal(err)
		}
		if len(page) == 0 {
			break
		}
		for _, chat := range page {
			got = append(got, chat.ChatID)
		}
		before = page[len(page)-1].ChatID
	}
	if want := fmt.Sprint([]uint{sent[4], sent[3], sent[1], sent[0]}); fmt.Sprint(got) != want {
		t.Errorf("got %v, want %s", got, want)
	}
}
