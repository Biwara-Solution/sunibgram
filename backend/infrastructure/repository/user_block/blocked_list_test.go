package userblockrepo_test

import (
	chatroommodel "github.com/sunibgram/domain/model/chat_room"
	sockethubsvciface "github.com/sunibgram/domain/service/socket_hub"
	chatroomrepo "github.com/sunibgram/infrastructure/repository/chat_room"
	"slices"
	"testing"

	userblockuc "github.com/sunibgram/application/usecase/user_block"
	followrepo "github.com/sunibgram/infrastructure/repository/follow"
	userrepo "github.com/sunibgram/infrastructure/repository/user"
	userblockrepo "github.com/sunibgram/infrastructure/repository/user_block"
	"github.com/sunibgram/infrastructure/testdb"
)

type hub struct {
	sockethubsvciface.IHub
	told [][]uint
}

func (h *hub) Send(people []uint, _ string, _ any) { h.told = append(h.told, people) }

// Everyone a person blocked can be reached, so everyone can be unblocked.
func TestBlockedPeopleHavePages(t *testing.T) {
	db, c := testdb.Open(t)
	for _, sql := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1,6) i",
		"INSERT INTO user_blocks (blocker_id, blocked_id, created_at) SELECT 1, i, now() + i * interval '1 second' FROM generate_series(2,6) i",
	} {
		if err := db.Exec(sql).Error; err != nil {
			t.Fatal(err)
		}
	}
	h := &hub{}
	rooms := chatroomrepo.NewChatRoomRepository(db, db, c)
	blocks := userblockuc.NewUserBlockService(userblockrepo.NewUserBlockRepository(db, db, c), userrepo.NewUserRepository(db, db, c), followrepo.NewFollowRepository(db, db, c), rooms, h)

	for page, want := range [][]uint{1: {6, 5}, 2: {4, 3}, 3: {2}, 4: {}} {
		if page == 0 {
			continue
		}
		people, err := blocks.GetBlockedUsers(1, page, 2)
		ids := []uint{}
		for _, person := range people {
			ids = append(ids, person.UserID)
		}
		if err != nil || !slices.Equal(ids, want) {
			t.Errorf("page %d: %v, want %v (%v)", page, ids, want, err)
		}
	}

	// Only two people with a conversation hear about it.
	if err := db.Exec("INSERT INTO chat_rooms (room_id, type, pair_key) VALUES (1, 'private', ?)", chatroommodel.PairKey(1, 2)).Error; err != nil {
		t.Fatal(err)
	}
	for _, err := range []error{blocks.Unblock(1, 2), blocks.Block(1, 2), blocks.Unblock(1, 3)} {
		if err != nil {
			t.Error(err)
		}
	}
	if len(h.told) != 2 || !slices.Equal(h.told[0], []uint{1, 2}) {
		t.Errorf("told %v, want 1 and 2 twice", h.told)
	}
}
