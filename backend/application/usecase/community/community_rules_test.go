package communityuc_test

import (
	"context"
	"testing"
	"time"

	"github.com/google/uuid"

	communityuc "github.com/sunibgram/application/usecase/community"
	communityeventuc "github.com/sunibgram/application/usecase/community_event"
	communitymodel "github.com/sunibgram/domain/model/community"
	communityeventsvciface "github.com/sunibgram/domain/service/community_event"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
	categoryrepo "github.com/sunibgram/infrastructure/repository/category"
	communityrepo "github.com/sunibgram/infrastructure/repository/community"
	communityeventrepo "github.com/sunibgram/infrastructure/repository/community_event"
	communitymemberrepo "github.com/sunibgram/infrastructure/repository/community_member"
	communityrequestrepo "github.com/sunibgram/infrastructure/repository/community_request"
	communityrulerepo "github.com/sunibgram/infrastructure/repository/community_rule"
	userrepo "github.com/sunibgram/infrastructure/repository/user"
	"github.com/sunibgram/infrastructure/testdb"
)

type noNotices struct {
	notificationsvciface.INotificationService
}

func (noNotices) Send(string, uint, uint, ...uint) error { return nil }

// 1 made the community, 2 is a member, 3 is a stranger.
func TestWhoMayDoWhatInACommunity(t *testing.T) {
	db, c := testdb.Open(t)
	ctx := context.Background()
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	refused := func(what string, err error) {
		t.Helper()
		if err == nil {
			t.Errorf("%s was allowed", what)
		}
	}
	must(db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 3) i").Error)
	groups, members := communityrepo.NewCommunityRepository(db, db, c), communitymemberrepo.NewCommunityMemberRepository(db, db, c)
	users := userrepo.NewUserRepository(db, db, c)
	service := communityuc.NewCommunityService(groups, members, communityrequestrepo.NewCommunityRequestRepository(db, db, c), users, categoryrepo.NewCategoryRepository(db, db, c),
		communityrulerepo.NewCommunityRuleRepository(db, db), nil, nil)

	var category uuid.UUID
	must(db.Raw("SELECT id FROM categories LIMIT 1").Row().Scan(&category))
	private, public := communitymodel.CommunityVisibilityPrivate, communitymodel.CommunityVisibilityPublic
	club, _, err := service.Create(ctx, 1, "Chess Club", "", []string{"Be kind"}, &category, private, nil)
	must(err)
	id := club.CommunityID
	_, _, err = service.Create(ctx, 2, "chess club", "", nil, &category, public, nil)
	refused("the same name in small letters", err)
	refused("the same name past the first check", groups.SaveWithTx(db, &communitymodel.Community{UserID: 2, Name: "CHESS CLUB", Visibility: public}))
	must(db.Exec("INSERT INTO community_members (community_id, user_id, role, joined_at) VALUES (?, 2, 'MEMBER', now())", id).Error)

	update := func(actor uint, to communitymodel.CommunityVisibility, confirm bool) error {
		_, _, err := service.Update(ctx, id, actor, "Chess Club", "", nil, nil, &category, to, nil, false, confirm)
		return err
	}
	refused("a member who changes the community", update(2, private, false))
	refused("opening the old posts of a private community without a question", update(1, public, false))
	refused("a member who deletes the community", service.Delete(ctx, id, 2))

	events := communityeventuc.NewCommunityEventService(communityeventrepo.NewCommunityEventRepository(db, db), members, groups, users, nil, nil, noNotices{})
	input := communityeventsvciface.CreateCommunityEventInput{Title: "Open day", StartTime: time.Now().Add(time.Hour), EndTime: time.Now().Add(2 * time.Hour), InviteeUserIDs: []uint{2}}
	_, err = events.Create(ctx, id, 2, input)
	refused("a member who makes an event", err)
	event, err := events.Create(ctx, id, 1, input)
	must(err)
	comment, err := events.AddComment(ctx, event.ID, 2, "I come")
	must(err)
	_, err = events.GetByID(ctx, event.ID, 3)
	refused("a stranger who opens an event", err)
	input.InviteeUserIDs = []uint{3}
	_, err = events.Update(ctx, event.ID, 1, input)
	refused("inviting a stranger to a private community", err)
	input.InviteeUserIDs, input.Title = nil, "Open evening"
	_, err = events.Update(ctx, event.ID, 1, input)
	must(err)
	if seen, err := events.GetByID(ctx, event.ID, 2); err != nil || seen.Event.Title != "Open evening" || seen.Event.CommentCount != 1 || len(seen.Invitees) != 1 {
		t.Errorf("after the change the guest sees %+v %v", seen, err)
	}

	// Whoever leaves a private community also loses its events.
	must(communityuc.NewCommunityMemberService(groups, members).Leave(ctx, id, 2))
	_, err = events.GetByID(ctx, event.ID, 2)
	refused("a former member who opens an event", err)
	_, err = events.UpdateComment(ctx, event.ID, comment.ID, 2, "still here")
	refused("a former member who writes through an old comment", err)
	if list, err := events.GetByCommunity(ctx, id, 2, 1, 10); err != nil || len(list) != 0 {
		t.Errorf("a former member still gets %d events (%v)", len(list), err)
	}

	must(update(1, public, true))
	if now, _ := service.GetByID(id); now == nil || now.Visibility != public {
		t.Error("the community did not become public")
	}
}
