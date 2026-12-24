package userrepo_test

import (
	"context"
	"fmt"
	"slices"
	"strings"
	"testing"
	"time"

	"gorm.io/gorm"

	threadmodel "github.com/sunibgram/domain/model/thread"
	userrepoiface "github.com/sunibgram/domain/repository/user"
	"github.com/sunibgram/infrastructure/cache"
	chatrepo "github.com/sunibgram/infrastructure/repository/chat"
	chatroomrepo "github.com/sunibgram/infrastructure/repository/chat_room"
	communityeventrepo "github.com/sunibgram/infrastructure/repository/community_event"
	communitymemberrepo "github.com/sunibgram/infrastructure/repository/community_member"
	communityrequestrepo "github.com/sunibgram/infrastructure/repository/community_request"
	eventrepo "github.com/sunibgram/infrastructure/repository/event"
	explorerepo "github.com/sunibgram/infrastructure/repository/explore"
	followrepo "github.com/sunibgram/infrastructure/repository/follow"
	notificationrepo "github.com/sunibgram/infrastructure/repository/notification"
	ownfeedrepo "github.com/sunibgram/infrastructure/repository/own_feed"
	threadrepo "github.com/sunibgram/infrastructure/repository/thread"
	userrepo "github.com/sunibgram/infrastructure/repository/user"
	"github.com/sunibgram/infrastructure/testdb"
)

const (
	leaver = 1 // username "goner"
	friend = 2
	other  = 3
	late   = 4
)

// openCampus makes a small campus in which the leaver touched everything.
func openCampus(t *testing.T) (*gorm.DB, *cache.Cache, userrepoiface.IUserRepository) {
	t.Helper()
	db, c := testdb.Open(t)
	for _, q := range []string{
		`INSERT INTO faculties (faculty_id, faculty_name) VALUES (901, 'Test faculty')`,
		`INSERT INTO users (user_id, name, user_name, email, password, role_id, created_at) SELECT i, 'Person '||i, CASE i WHEN 1 THEN 'goner' ELSE 'u'||i END, 'u'||i||'@test', '',
			(SELECT role_id FROM roles WHERE name = 'user'), now() FROM generate_series(1, 5) i`,
		`INSERT INTO user_settings (user_id) SELECT i FROM generate_series(1, 5) i ON CONFLICT DO NOTHING`,
		`INSERT INTO user_profiles (user_id, bio, avatar_object_name, banner_object_name) VALUES (1, 'goner bio', 'avatar/1.jpg', 'banner/1.jpg'), (2, '', '', '')`,
		`INSERT INTO user_faculties (user_id, faculty_id) SELECT i, 901 FROM generate_series(1, 5) i`,
		`INSERT INTO user_relationships (follower_id, following_id, created_at) VALUES (1, 2, now()), (2, 1, now()), (1, 3, now()), (3, 1, now()), (2, 3, now()), (3, 2, now())`,
		`INSERT INTO user_stats (user_id, follower_count, following_count) VALUES (1, 2, 2), (2, 2, 2), (3, 2, 2)`,
		`INSERT INTO follow_requests (target_id, requester_id) VALUES (4, 1), (4, 3)`,
		// 10 and 11 are the leaver's. 20 is the friend's, and the leaver answered, liked, saved and reposted it.
		`INSERT INTO threads (thread_id, user_id, type, content, parent_id, root_id, original_thread_id, like_count, comment_count, repost_count, bookmark_count, created_at) VALUES
			(10, 1, 'POST', 'goner post', NULL, NULL, NULL, 1, 1, 1, 0, now()),
			(11, 1, 'POST', 'goner answer', 20, 20, NULL, 0, 0, 0, 0, now()),
			(12, 1, 'POST', 'goner answer again', 20, 20, NULL, 0, 0, 0, 0, now()),
			(13, 1, 'REPOST', '', NULL, NULL, 20, 0, 0, 0, 0, now()),
			(20, 2, 'POST', 'post of a friend', NULL, NULL, NULL, 2, 3, 2, 2, now()),
			(21, 3, 'POST', 'answer to goner', 10, 10, NULL, 0, 0, 0, 0, now()),
			(22, 3, 'REPOST', '', NULL, NULL, 10, 0, 0, 0, 0, now()),
			(23, 3, 'POST', 'answer to the friend', 20, 20, NULL, 0, 0, 0, 0, now()),
			(24, 3, 'REPOST', '', NULL, NULL, 20, 0, 0, 0, 0, now())`,
		`INSERT INTO likes (user_id, thread_id, created_at) VALUES (1, 20, now()), (3, 20, now() - interval '1 hour'), (2, 10, now())`,
		`INSERT INTO bookmarks (user_id, thread_id, created_at) VALUES (1, 20, now()), (3, 20, now())`,
		`INSERT INTO thread_media (thread_id, object_name) VALUES (10, 'post/1.jpg'), (20, 'post/2.jpg')`,
		`INSERT INTO thread_polls (poll_id, thread_id, question, ends_at, total_votes) VALUES (1, 20, '?', now(), 2), (2, 10, '?', now(), 0)`,
		`INSERT INTO thread_poll_options (option_id, poll_id, label, object_name, position, vote_count) VALUES (1, 1, 'a', NULL, 1, 2), (2, 2, 'b', 'poll/1.jpg', 1, 0)`,
		`INSERT INTO thread_poll_votes (poll_id, option_id, user_id) VALUES (1, 1, 1), (1, 1, 3)`,
		// 1: the leaver is the only admin. 2: only the leaver is in it. 3: somebody else runs it.
		`INSERT INTO communities (community_id, user_id, name, visibility, member_count, banner_object_name) VALUES (1, 1, 'Shared', 'PUBLIC', 3, 'community-banner/1.jpg'), (2, 1, 'Alone', 'PUBLIC', 1, 'community-banner/2.jpg'), (3, 2, 'Friends', 'PRIVATE', 2, '')`,
		`INSERT INTO community_members (community_id, user_id, role, joined_at) VALUES (1, 1, 'ADMIN', now() - interval '9 days'), (1, 3, 'MEMBER', now() - interval '2 days'), (1, 2, 'MEMBER', now() - interval '5 days'),
			(2, 1, 'ADMIN', now()), (3, 2, 'ADMIN', now()), (3, 1, 'MEMBER', now())`,
		`INSERT INTO community_requests (community_id, user_id, status, created_at) VALUES (3, 3, 'PENDING', now())`,
		`INSERT INTO community_events (id, community_id, created_by_user_id, title, start_time, end_time, comment_count) VALUES (1, 1, 1, 'Meeting', now(), now(), 2)`,
		`INSERT INTO community_events (id, community_id, created_by_user_id, title, start_time, end_time, banner_object_name) VALUES (2, 2, 1, 'Alone meeting', now(), now(), 'event-banner/2.jpg')`,
		`INSERT INTO community_event_comments (id, community_event_id, user_id, content, created_at) VALUES (1, 1, 1, 'goner comment', now()), (2, 1, 2, 'comment', now())`,
		`INSERT INTO community_event_invitees (community_event_id, user_id, created_at) VALUES (1, 1, now()), (1, 2, now())`,
		`UPDATE community_events SET pinned_comment_id = 1`,
		`INSERT INTO events (id, user_id, title, status, start_time, end_time, participant_count, banner_object_name, docs) VALUES
			('joined', 1, 'Joined', 'approved', now() + interval '9 days', now() + interval '10 days', 1, 'event-banner/1.jpg', '[{"object_name":"document-event/1.pdf"}]'),
			('empty', 1, 'Empty', 'approved', now() + interval '9 days', now() + interval '10 days', 0, '', '[]'),
			('theirs', 2, 'Theirs', 'approved', now() + interval '9 days', now() + interval '10 days', 2, '', '[]')`,
		`INSERT INTO event_participants (event_id, user_id, joined_at) VALUES ('joined', 2, now()), ('theirs', 1, now()), ('theirs', 3, now())`,
		// 1: private with the friend. 2: a group. 3: a group with nobody else.
		`INSERT INTO chat_rooms (room_id, type, name, member_count, pair_key, avatar_url, updated_at) VALUES (1, 'private', NULL, 2, '1:2', NULL, now()), (2, 'group', 'Group', 3, NULL, NULL, now()), (3, 'group', 'Mine', 1, NULL, 'https://files.test/group-avatar/1.jpg', now())`,
		`INSERT INTO chat_room_members (room_id, user_id, joined_at) VALUES (1, 1, now()), (1, 2, now()), (2, 1, now() - interval '1 day'), (2, 2, now()), (2, 3, now()), (3, 1, now())`,
		`INSERT INTO chats (chat_id, room_id, sender_id, message, created_at) VALUES (1, 1, 1, 'x', now()), (2, 1, 2, 'x', now()), (3, 2, 1, 'x', now())`,
		`INSERT INTO chat_media (chat_id, object_name, media_type) VALUES (1, 'chat/1.jpg', 'image/jpeg'), (2, 'chat/2.jpg', 'image/jpeg')`,
		`INSERT INTO feeds (feed_id, user_id, name, topics, is_public) VALUES (1, 1, 'Goner feed', '["lab"]', true)`,
		`INSERT INTO feed_followers (user_id, feed_id) VALUES (2, 1)`,
		`INSERT INTO notifications (type, sender_user_id, recipient_user_id, reference_id, created_at) VALUES ('follow', 1, 2, 1, now()), ('like', 1, 2, 20, now())`,
		`INSERT INTO feedbacks (id, user_id, type, body) VALUES ('00000000-0000-0000-0000-000000000004', 1, 'bug', 'x')`,
		`INSERT INTO feedback_media (feedback_id, object_name) VALUES ('00000000-0000-0000-0000-000000000004', 'post/3.jpg')`,
		`INSERT INTO verification_codes (email, code, type, expires_at, created_at) VALUES ('u1@test', 'x', 'CHANGE_PASSWORD', now(), now())`,
		`INSERT INTO violations (id, name, description) VALUES ('00000000-0000-0000-0000-000000000001', 'Spam test', '') ON CONFLICT DO NOTHING`,
		`INSERT INTO reports (id, reporter_id, reported_user_id, reported_post_id, violation_id, explanation, post_text) VALUES
			('00000000-0000-0000-0000-000000000002', 2, 1, 10, '00000000-0000-0000-0000-000000000001', '', 'goner post')`,
		`INSERT INTO event_reviews (id, event_id, admin_id, action, created_at) VALUES ('00000000-0000-0000-0000-000000000003', 'theirs', 1, 'approved', now())`,
	} {
		if err := db.Exec(q).Error; err != nil {
			t.Fatalf("%v\n%s", err, q)
		}
	}
	return db, c, userrepo.NewUserRepository(db, db, c)
}

// everythingSeenBy puts all that one person sees of others into one text.
func everythingSeenBy(t *testing.T, db *gorm.DB, c *cache.Cache, viewer uint) map[string]string {
	t.Helper()
	ctx := context.Background()
	users, follows := userrepo.NewUserRepository(db, db, c), followrepo.NewFollowRepository(db, db, c)
	threads, explore := threadrepo.NewThreadRepository(db, db, c), explorerepo.NewExploreRepository(db, c)
	members, rooms := communitymemberrepo.NewCommunityMemberRepository(db, db, c), chatroomrepo.NewChatRoomRepository(db, db, c)
	events, communityEvents := eventrepo.NewEventRepository(db, db, c), communityeventrepo.NewCommunityEventRepository(db, db)
	seen := map[string]string{}
	add := func(place string, value any, err error) {
		t.Helper()
		if err != nil {
			t.Fatalf("%s: %v", place, err)
		}
		seen[place] = fmt.Sprintf("%+v", value)
	}
	one := func(place string, value any, err error) {
		if err == nil {
			seen[place] = fmt.Sprintf("%+v", value)
		} else {
			seen[place] = "not found"
		}
	}
	user, err := users.FindByID(leaver)
	one("profile", user, err)
	user, err = users.FindByUserName("goner")
	one("mention", user, err)
	byIDs, err := users.FindByIDs([]uint{leaver, other})
	add("people", byIDs, err)
	share, err := users.SearchForShare(ctx, "goner", viewer)
	add("share", share, err)
	admin, _, err := users.FindForAdmin("goner", "", 1, 20)
	add("admin", admin, err)

	following, _, err := follows.GetFollowing(viewer, 1, 20)
	add("following", following, err)
	followers, _, err := follows.GetFollowers(viewer, 1, 20)
	add("followers", followers, err)
	asked, _, err := follows.Requests(late, 1, 20)
	add("follow requests", asked, err)
	names, err := follows.FollowedByNames(viewer, other, 5)
	add("followed by", names, err)
	mentions, err := follows.SearchMentionUsers(ctx, viewer, "goner")
	add("mention search", mentions, err)
	compare, err := follows.HydrateCompareUsers(ctx, []uint{leaver})
	add("compare", compare, err)

	found, err := explore.FindPeople(ctx, "goner", viewer, 1, 20)
	add("search", found, err)
	for name, suggest := range map[string]func() (any, error){
		"suggested by faculty": func() (any, error) { return explore.FindFacultySuggestions(ctx, 5, 1, 20) },
		"suggested at random":  func() (any, error) { return explore.FindRandomSuggestions(ctx, 5, 1, 20) },
	} {
		people, err := suggest()
		add(name, people, err)
	}

	page, err := threads.ForYou(ctx, viewer, "", 20)
	if err != nil {
		t.Fatal(err)
	}
	var texts []string
	for _, post := range page.Threads {
		texts = append(texts, post.User.UserName+": "+post.Content)
	}
	for _, parent := range page.Parents {
		if parent != nil {
			texts = append(texts, parent.User.UserName)
		}
	}
	add("for you", texts, nil)
	visible, err := threads.VisibleIDs(viewer, []uint{10, 11, 12, 13, 22})
	seen["posts"] = strings.Repeat("goner ", len(visible))
	if err != nil {
		t.Fatal(err)
	}
	why, err := threads.WhyHidden(viewer, 10)
	add("why hidden", why, err)
	reactions, err := threads.Reactions(ctx, viewer, 20, "", 1, 20)
	if err != nil {
		t.Fatal(err)
	}
	if slices.ContainsFunc(reactions, func(r threadmodel.Reaction) bool { return r.UserID == leaver }) {
		seen["reactions"] = "goner"
	}

	people, err := members.FindPeople(ctx, 1, viewer, "", "", true, 1, 20)
	add("members", people, err)
	event, err := communityEvents.FindByID(1)
	add("community event", event.Creator, err)
	comments, err := communityEvents.FindComments(1, 1, 20)
	add("event comments", comments, err)
	invited, err := communityEvents.FindInvitees(1)
	add("invited", invited, err)
	pending, err := communityrequestrepo.NewCommunityRequestRepository(db, db, c).FindPending(ctx, 3)
	add("join requests", pending, err)

	open, err := events.List(ctx, viewer, threadmodel.EventFilter{}, 1, 20)
	add("events", open, err)
	joined, err := events.List(ctx, viewer, threadmodel.EventFilter{Joined: true}, 1, 20)
	add("joined events", joined, err)

	list, _, err := rooms.ListForUser(viewer, "", 20)
	if err != nil {
		t.Fatal(err)
	}
	texts = nil
	for _, room := range list {
		texts = append(texts, fmt.Sprintf("%+v %+v %s", room.OtherUser, room.LastMessage, room.BlockedBy))
	}
	add("rooms", texts, nil)
	inGroup, err := rooms.FindMembers(2, viewer)
	add("group", inGroup, err)
	messages, err := chatrepo.NewChatRepository(db, db).FindByRoomID(2, 0, 20)
	add("messages", messages, err)

	activity, err := notificationrepo.NewNotificationRepository(db, db).List(ctx, viewer, nil, "", time.Time{}, 20)
	add("activity", activity, err)
	feeds, err := ownfeedrepo.NewOwnFeedRepository(db, db).List(viewer)
	add("feeds", feeds, err)
	return seen
}

func stay() error { return nil }

func TestLeavingHidesThePersonEverywhere(t *testing.T) {
	db, c, users := openCampus(t)
	before := everythingSeenBy(t, db, c, friend)
	hiddenBefore := []string{"why hidden", "join requests"} // nothing of the leaver is there, or only a name of others
	for place, text := range before {
		if !strings.Contains(text, "goner") && !strings.Contains(text, "Goner") && !slices.Contains(hiddenBefore, place) {
			t.Errorf("the test checks nothing in %q: %s", place, text)
		}
	}

	cancelled, err := users.StartDeletion(leaver, time.Now().Add(30*24*time.Hour), stay)
	if err != nil || !slices.Equal(cancelled, []string{"joined"}) {
		t.Fatalf("cancelled events: %v (%v)", cancelled, err)
	}
	for place, text := range everythingSeenBy(t, db, c, friend) {
		if strings.Contains(text, "goner") || strings.Contains(text, "Goner") {
			t.Errorf("%s still shows the person: %s", place, text)
		}
	}
	rooms := chatroomrepo.NewChatRoomRepository(db, db, c)
	if blocked, err := rooms.IsPrivateRoomBlocked(1, friend); err != nil || !blocked {
		t.Errorf("messages to the hidden person: blocked %v (%v)", blocked, err)
	}
	if blocked, err := rooms.IsPrivateRoomBlocked(2, friend); err != nil || blocked {
		t.Errorf("messages to the group: blocked %v (%v)", blocked, err)
	}
	joined, err := eventrepo.NewEventRepository(db, db, c).List(context.Background(), friend, threadmodel.EventFilter{Joined: true}, 1, 20)
	if err != nil || len(joined) != 1 || joined[0].Status != threadmodel.EventCancelled {
		t.Errorf("people who joined must still see that the event is cancelled: %+v (%v)", joined, err)
	}
	if taken, err := users.ExistsByUserName("goner"); err != nil || !taken {
		t.Errorf("somebody else could take the username (%v)", err)
	}

	if kept, err := users.KeepAccount(leaver); err != nil || !kept {
		t.Fatalf("kept %v (%v)", kept, err)
	}
	after := everythingSeenBy(t, db, c, friend)
	for _, place := range []string{"profile", "search", "followers", "for you", "posts", "rooms", "members", "feeds", "activity"} {
		if !strings.Contains(after[place], "oner") {
			t.Errorf("%s does not show the person again: %s", place, after[place])
		}
	}
}

func TestLeavingHandsOverCommunities(t *testing.T) {
	db, c, users := openCampus(t)
	if _, err := users.StartDeletion(leaver, time.Now().Add(time.Hour), stay); err != nil {
		t.Fatal(err)
	}
	admins := func() (ids []uint) {
		t.Helper()
		if err := db.Raw("SELECT user_id FROM community_members WHERE community_id = 1 AND role = 'ADMIN' AND admin_since IS NOT NULL").Scan(&ids).Error; err != nil {
			t.Fatal(err)
		}
		return ids
	}
	if got := admins(); !slices.Equal(got, []uint{friend}) {
		t.Errorf("new admins %v, want the one who is in it the longest", got)
	}
	// The hidden admin must not count, or the community would be left without anyone who can act.
	if err := communitymemberrepo.NewCommunityMemberRepository(db, db, c).Delete(1, friend); err == nil {
		t.Error("the last admin that people can reach left")
	}
}

func TestTheLastAdminOfTheAppStays(t *testing.T) {
	db, _, users := openCampus(t)
	makeAdmin := func(id uint) {
		if err := db.Exec("UPDATE users SET role_id = (SELECT role_id FROM roles WHERE name = 'admin') WHERE user_id = ?", id).Error; err != nil {
			t.Fatal(err)
		}
	}
	makeAdmin(leaver)
	if _, err := users.StartDeletion(leaver, time.Now().Add(time.Hour), stay); err == nil || err.Error() != "you are the only admin of the app" {
		t.Errorf("got %v", err)
	}
	makeAdmin(friend)
	if _, err := users.StartDeletion(leaver, time.Now().Add(time.Hour), stay); err != nil {
		t.Error(err)
	}
	if _, err := users.StartDeletion(friend, time.Now().Add(time.Hour), stay); err == nil {
		t.Error("the other admin is leaving already, so this one is the last")
	}
}

func TestDeleteAccount(t *testing.T) {
	db, _, users := openCampus(t)
	ctx := context.Background()
	number := func(sql string) (n int) {
		t.Helper()
		if err := db.Raw(sql).Scan(&n).Error; err != nil {
			t.Fatalf("%v: %s", err, sql)
		}
		return n
	}
	if _, err := users.StartDeletion(leaver, time.Now().Add(time.Hour), stay); err != nil {
		t.Fatal(err)
	}
	if due, err := users.DueForDeletion(ctx); err != nil || len(due) != 0 {
		t.Fatalf("due too early: %v (%v)", due, err)
	}
	if err := users.DeleteAccount(ctx, leaver); err != nil || number("SELECT count(*) FROM users WHERE user_id = 1") != 1 {
		t.Fatalf("an account was deleted before its time (%v)", err)
	}
	if err := db.Exec("UPDATE users SET delete_after = now() - interval '1 minute' WHERE user_id = 1").Error; err != nil {
		t.Fatal(err)
	}
	if kept, err := users.KeepAccount(leaver); err != nil || kept {
		t.Fatalf("an account came back after its time (%v)", err)
	}
	if due, err := users.DueForDeletion(ctx); err != nil || len(due) != 1 || due[0].UserID != leaver || due[0].Email == "" {
		t.Fatalf("due: %v (%v)", due, err)
	}

	files, err := users.StoredFiles(ctx, leaver)
	slices.Sort(files)
	want := []string{"avatar/1.jpg", "banner/1.jpg", "chat/1.jpg", "community-banner/2.jpg", "document-event/1.pdf", "event-banner/1.jpg", "event-banner/2.jpg", "group-avatar/1.jpg", "poll/1.jpg", "post/1.jpg", "post/3.jpg"}
	if err != nil || !slices.Equal(files, want) {
		t.Errorf("files\n%v, want\n%v (%v)", files, want, err)
	}

	for range 2 { // the job may run again
		if err := users.DeleteAccount(ctx, leaver); err != nil {
			t.Fatal(err)
		}
	}
	for what, check := range map[string]struct {
		sql  string
		want int
	}{
		"the account":              {"SELECT count(*) FROM users WHERE user_id = 1", 0},
		"posts of the person":      {"SELECT count(*) FROM threads WHERE user_id = 1", 0},
		"reposts of those posts":   {"SELECT count(*) FROM threads WHERE thread_id = 22", 0},
		"answers by others":        {"SELECT count(*) FROM threads WHERE thread_id IN (21, 23, 24)", 3},
		"likes":                    {"SELECT like_count FROM threads WHERE thread_id = 20", 1},
		"saves":                    {"SELECT bookmark_count FROM threads WHERE thread_id = 20", 1},
		"reposts":                  {"SELECT repost_count FROM threads WHERE thread_id = 20", 1},
		"replies":                  {"SELECT comment_count FROM threads WHERE thread_id = 20", 1},
		"votes for the option":     {"SELECT vote_count FROM thread_poll_options WHERE option_id = 1", 1},
		"votes":                    {"SELECT total_votes FROM thread_polls WHERE poll_id = 1", 1},
		"followers of the friend":  {"SELECT follower_count FROM user_stats WHERE user_id = 2", 1},
		"the friend follows":       {"SELECT following_count FROM user_stats WHERE user_id = 2", 1},
		"members":                  {"SELECT member_count FROM communities WHERE community_id = 1", 2},
		"founder":                  {"SELECT user_id FROM communities WHERE community_id = 1", friend},
		"empty communities":        {"SELECT count(*) FROM communities WHERE community_id = 2", 0},
		"event of the community":   {"SELECT created_by_user_id FROM community_events WHERE id = 1", friend},
		"comments":                 {"SELECT comment_count FROM community_events WHERE id = 1", 1},
		"pinned comment":           {"SELECT count(*) FROM community_events WHERE pinned_comment_id IS NOT NULL", 0},
		"events of the person":     {"SELECT count(*) FROM events WHERE user_id = 1", 0},
		"going to another event":   {"SELECT participant_count FROM events WHERE id = 'theirs'", 1},
		"messages of the person":   {"SELECT count(*) FROM chats WHERE chat_id IN (1, 3)", 0},
		"messages of the friend":   {"SELECT count(*) FROM chats WHERE chat_id = 2", 1},
		"people in the group":      {"SELECT member_count FROM chat_rooms WHERE room_id = 2", 2},
		"empty groups":             {"SELECT count(*) FROM chat_rooms WHERE room_id = 3", 0},
		"codes by email":           {"SELECT count(*) FROM verification_codes WHERE email = 'u1@test'", 0},
		"report without the name":  {"SELECT count(*) FROM reports WHERE post_text = 'goner post' AND reported_user_id IS NULL", 1},
		"what the person reviewed": {"SELECT count(*) FROM event_reviews WHERE admin_id IS NULL", 1},
	} {
		if got := number(check.sql); got != check.want {
			t.Errorf("%s: %d, want %d", what, got, check.want)
		}
	}
	// The email and the username are free again.
	if err := db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (9, 'New', 'goner', 'u1@test', '', 1)").Error; err != nil {
		t.Error(err)
	}
	var problem string
	if err := db.Raw("SELECT community_id::text FROM communities c WHERE NOT EXISTS (SELECT 1 FROM community_members m WHERE m.community_id = c.community_id AND m.role = 'ADMIN')").Scan(&problem).Error; err != nil || problem != "" {
		t.Errorf("community %s has no admin (%v)", problem, err)
	}
}
