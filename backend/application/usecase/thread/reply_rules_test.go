package threaduc_test

import (
	"context"
	"fmt"
	threadsvciface "github.com/sunibgram/domain/service/thread"
	"testing"

	threaduc "github.com/sunibgram/application/usecase/thread"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
	communityrepo "github.com/sunibgram/infrastructure/repository/community"
	communitymemberrepo "github.com/sunibgram/infrastructure/repository/community_member"
	eventrepo "github.com/sunibgram/infrastructure/repository/event"
	followrepo "github.com/sunibgram/infrastructure/repository/follow"
	hashtagrepo "github.com/sunibgram/infrastructure/repository/hashtag"
	threadrepo "github.com/sunibgram/infrastructure/repository/thread"
	userrepo "github.com/sunibgram/infrastructure/repository/user"
	userblockrepo "github.com/sunibgram/infrastructure/repository/user_block"
	usersettingsrepo "github.com/sunibgram/infrastructure/repository/user_settings"
	"github.com/sunibgram/infrastructure/testdb"
)

type quiet struct {
	notificationsvciface.INotificationService
}

func (quiet) Send(string, uint, uint, ...uint) error { return nil }

// Person 1 wrote everything. 2 is followed by 1, 3 and 1 follow each other, 4 follows 1, 5 is a
// stranger, 6 has a block with 1 and 7 is banned from both communities.
func TestWhoMayReply(t *testing.T) {
	db, c := testdb.Open(t)
	for _, sql := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 8) i",
		"INSERT INTO user_relationships (follower_id, following_id) VALUES (1, 2), (1, 3), (3, 1), (4, 1), (4, 8)",
		"INSERT INTO user_blocks (blocker_id, blocked_id) VALUES (1, 6)",
		"INSERT INTO user_settings (user_id, is_private) VALUES (8, true)",
		"INSERT INTO communities (community_id, user_id, name, visibility) VALUES (1, 1, 'open', 'PUBLIC'), (2, 1, 'closed', 'PRIVATE')",
		"INSERT INTO community_members (community_id, user_id, role) VALUES (1, 1, 'ADMIN'), (2, 1, 'ADMIN'), (2, 5, 'MEMBER')",
		"INSERT INTO community_bans (community_id, user_id, banned_by) VALUES (1, 7, 1), (2, 7, 1)",
		`INSERT INTO threads (thread_id, user_id, content, reply_permission, community_id) VALUES
			(10, 1, 'everyone', 'EVERYONE', NULL), (20, 1, 'people I follow', 'FOLLOWING', NULL), (30, 1, 'both follow', 'MUTUAL', NULL),
			(40, 1, 'open community', 'EVERYONE', 1), (50, 1, 'closed community', 'EVERYONE', 2), (60, 8, 'private account', 'EVERYONE', NULL)`,
		"ALTER SEQUENCE threads_thread_id_seq RESTART 1000",
		"INSERT INTO threads (thread_id, user_id, content, type, parent_id, root_id) VALUES (21, 2, 'an answer', 'REPLY', 20, 20)",
	} {
		if err := db.Exec(sql).Error; err != nil {
			t.Fatal(err)
		}
	}
	service := threaduc.NewThreadService(threadrepo.NewThreadRepository(db, db, c), hashtagrepo.NewHashtagRepository(db, db, c), eventrepo.NewEventRepository(db, db, c),
		communityrepo.NewCommunityRepository(db, db, c), communitymemberrepo.NewCommunityMemberRepository(db, db, c), usersettingsrepo.NewUserSettingsRepository(db, db, c),
		followrepo.NewFollowRepository(db, db, c), userblockrepo.NewUserBlockRepository(db, db, c), quiet{}, userrepo.NewUserRepository(db, db, c))

	for _, post := range []struct {
		id   uint
		what string
		may  string
	}{
		{10, "everyone", "[1 2 3 4 5 7 8]"},
		{20, "people the author follows", "[1 2 3]"},
		{21, "an answer under that post", "[1 2 3]"},
		{30, "both follow each other", "[1 3]"},
		{40, "an open community", "[1 2 3 4 5 8]"},
		{50, "a closed community", "[1 5]"},
		{60, "a private account", "[4 8]"},
	} {
		may := []uint{}
		for person := uint(1); person <= 8; person++ {
			parent := post.id
			if _, err := service.Create(context.Background(), person, threadsvciface.NewPost{Content: "hi", ParentID: &parent}); err == nil {
				may = append(may, person)
			}
		}
		if got := fmt.Sprint(may); got != post.may {
			t.Errorf("%s: %s may reply, want %s", post.what, got, post.may)
		}
	}
}
