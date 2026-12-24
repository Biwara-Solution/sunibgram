package communityrequestuc_test

import (
	"context"
	"testing"

	communityrequestuc "github.com/sunibgram/application/usecase/community_request"
	communitymembermodel "github.com/sunibgram/domain/model/community_member"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
	communityrepo "github.com/sunibgram/infrastructure/repository/community"
	communitymemberrepo "github.com/sunibgram/infrastructure/repository/community_member"
	communityrequestrepo "github.com/sunibgram/infrastructure/repository/community_request"
	userblockrepo "github.com/sunibgram/infrastructure/repository/user_block"
	"github.com/sunibgram/infrastructure/testdb"
)

type noNotices struct {
	notificationsvciface.INotificationService
}

func (noNotices) Send(string, uint, uint, ...uint) error { return nil }

// 1 is the admin, 2 a member, 3 is banned and 4 asks to come in.
func TestWhoMayAskAndWhoMayApprove(t *testing.T) {
	db, c := testdb.Open(t)
	ctx := context.Background()
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	for _, sql := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 4) i",
		"INSERT INTO communities (community_id, user_id, name, visibility, member_count) VALUES (1, 1, 'closed', 'PRIVATE', 2)",
		"INSERT INTO community_members (community_id, user_id, role, joined_at) VALUES (1, 1, 'ADMIN', now()), (1, 2, 'MEMBER', now())",
		"INSERT INTO community_bans (community_id, user_id, banned_by) VALUES (1, 3, 1)",
	} {
		must(db.Exec(sql).Error)
	}
	service := communityrequestuc.NewCommunityRequestService(communityrepo.NewCommunityRepository(db, db, c), communitymemberrepo.NewCommunityMemberRepository(db, db, c),
		communityrequestrepo.NewCommunityRequestRepository(db, db, c), userblockrepo.NewUserBlockRepository(db, db, c), noNotices{})

	if err := service.Send(ctx, 1, 3); err == nil || err.Error() != communitymembermodel.BannedMessage {
		t.Errorf("a banned person asks to join: %v", err)
	}
	must(service.Send(ctx, 1, 4))
	for _, actor := range []uint{2, 3, 4} {
		_, listErr := service.GetPending(ctx, 1, actor)
		for what, err := range map[string]error{"approves": service.Approve(ctx, 1, actor, 4), "declines": service.Decline(ctx, 1, actor, 4), "reads the requests": listErr} {
			if err == nil || err.Error() != "forbidden" {
				t.Errorf("person %d %s: %v", actor, what, err)
			}
		}
	}
	must(service.Approve(ctx, 1, 1, 4))
	if err := service.Approve(ctx, 1, 1, 4); err == nil {
		t.Error("a request was approved twice")
	}
	var got struct{ Members, Counted int }
	must(db.Raw("SELECT (SELECT count(*) FROM community_members WHERE community_id = 1) AS members, member_count AS counted FROM communities WHERE community_id = 1").Scan(&got).Error)
	if got.Members != 3 || got.Counted != 3 {
		t.Errorf("%d members, counted %d, want 3", got.Members, got.Counted)
	}
}
