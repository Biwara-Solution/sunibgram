package chatroomuc_test

import (
	"context"
	"testing"

	chatroomuc "github.com/sunibgram/application/usecase/chat_room"
	chatroomrepo "github.com/sunibgram/infrastructure/repository/chat_room"
	userrepo "github.com/sunibgram/infrastructure/repository/user"
	userblockrepo "github.com/sunibgram/infrastructure/repository/user_block"
	"github.com/sunibgram/infrastructure/testdb"
)

// 1 to 102 are students. 1 blocked 101, and 102 blocked 1.
func TestWhoMayBeInAChatAndWhoRunsAGroup(t *testing.T) {
	t.Setenv("CHAT_MASTER_KEY", "0123456789abcdef0123456789abcdef")
	db, c := testdb.Open(t)
	ctx := context.Background()
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	refused := func(what, why string, err error) {
		t.Helper()
		if err == nil || err.Error() != why {
			t.Errorf("%s: got %v, want %q", what, err, why)
		}
	}
	must(db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 102) i").Error)
	must(db.Exec("INSERT INTO user_blocks (blocker_id, blocked_id) VALUES (1, 101), (102, 1)").Error)
	rooms := chatroomrepo.NewChatRoomRepository(db, db, c)
	service := chatroomuc.NewChatRoomService(rooms, userrepo.NewUserRepository(db, db, c), userblockrepo.NewUserBlockRepository(db, db, c), nil)

	for _, blocked := range []uint{101, 102} {
		_, err := service.CreatePrivate(ctx, 1, blocked)
		refused("a private chat across a block", "blocked", err)
		_, err = service.CreateGroup(ctx, 1, "g", nil, []uint{blocked})
		refused("a new group with a blocked person", "blocked", err)
	}

	everyone := []uint{}
	for id := uint(1); id <= 100; id++ {
		everyone = append(everyone, id)
	}
	_, err := service.CreateGroup(ctx, 103, "g", nil, everyone)
	refused("a new group of 101", "group is full", err)
	full, err := service.CreateGroup(ctx, 1, "full", nil, everyone)
	must(err)
	_, _, err = service.AddMemberToGroup(ctx, full.RoomID, 2, []uint{101})
	refused("person 101 in a group of 100", "group is full", err)

	small, err := service.CreateGroup(ctx, 1, "small", nil, []uint{2})
	must(err)
	for _, blocked := range []uint{101, 102} {
		_, _, err = service.AddMemberToGroup(ctx, small.RoomID, 1, []uint{blocked})
		refused("adding across a block", "blocked", err)
	}

	// 5 starts the group and owns it. Lower ids must not win over time in the group.
	group, err := service.CreateGroup(ctx, 5, "study", nil, []uint{3})
	must(err)
	_, _, err = service.AddMemberToGroup(ctx, group.RoomID, 5, []uint{2})
	must(err)
	refused("a member removes somebody", "forbidden", service.RemoveMember(ctx, group.RoomID, 3, 2))
	refused("a member removes the owner", "forbidden", service.RemoveMember(ctx, group.RoomID, 3, 5))
	refused("a member deletes the group", "forbidden", service.DeleteGroup(ctx, group.RoomID, 3))
	refused("a stranger renames", "forbidden", service.UpdateGroup(ctx, group.RoomID, 4, "mine", nil, nil))
	_, _, err = service.AddMemberToGroup(ctx, group.RoomID, 4, []uint{4})
	refused("a stranger adds themselves", "forbidden", err)

	must(service.LeaveGroup(ctx, group.RoomID, 5))
	refused("the old owner deletes", "forbidden", service.DeleteGroup(ctx, group.RoomID, 5))
	refused("the newest member deletes", "forbidden", service.DeleteGroup(ctx, group.RoomID, 2))
	must(service.RemoveMember(ctx, group.RoomID, 3, 2))
	must(service.DeleteGroup(ctx, group.RoomID, 3))
}
