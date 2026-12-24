package communityuc_test

import (
	"context"
	"testing"

	communityuc "github.com/sunibgram/application/usecase/community"
	communitymembermodel "github.com/sunibgram/domain/model/community_member"
	communityrepo "github.com/sunibgram/infrastructure/repository/community"
	communitymemberrepo "github.com/sunibgram/infrastructure/repository/community_member"
	"github.com/sunibgram/infrastructure/testdb"
)

// 1 is the admin, 2 and 3 are members, 4 is a stranger.
func TestOnlyAdminsPromoteAndBan(t *testing.T) {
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
		"INSERT INTO communities (community_id, user_id, name, visibility, member_count) VALUES (1, 1, 'open', 'PUBLIC', 3)",
		"INSERT INTO community_members (community_id, user_id, role, joined_at, admin_since) VALUES (1, 1, 'ADMIN', now(), now()), (1, 2, 'MEMBER', now(), NULL), (1, 3, 'MEMBER', now(), NULL)",
	} {
		must(db.Exec(sql).Error)
	}
	members := communitymemberrepo.NewCommunityMemberRepository(db, db, c)
	service := communityuc.NewCommunityMemberService(communityrepo.NewCommunityRepository(db, db, c), members)
	const admin = communitymembermodel.CommunityMemberRoleAdmin
	refused := func(what string, err error) {
		t.Helper()
		if err == nil || err.Error() != "forbidden" {
			t.Errorf("%s: got %v, want forbidden", what, err)
		}
	}

	for _, actor := range []uint{2, 4} {
		refused("promoting themselves", service.UpdateRole(ctx, 1, actor, actor, admin))
		refused("promoting somebody", service.UpdateRole(ctx, 1, actor, 3, admin))
		refused("banning", service.Ban(ctx, 1, actor, 3, ""))
	}
	must(service.Ban(ctx, 1, 1, 3, ""))
	for _, actor := range []uint{2, 3, 4} {
		refused("lifting a ban", service.LiftBan(ctx, 1, actor, 3))
	}
	if err := service.Join(ctx, 1, 3); err == nil || err.Error() != communitymembermodel.BannedMessage {
		t.Errorf("a banned person joins: %v", err)
	}
	must(service.LiftBan(ctx, 1, 1, 3))
	must(service.Join(ctx, 1, 3))
	must(service.UpdateRole(ctx, 1, 1, 2, admin))
	if got, err := members.FindMember(1, 2); err != nil || !got.IsAdmin() {
		t.Errorf("an admin could not promote: %+v %v", got, err)
	}
}
