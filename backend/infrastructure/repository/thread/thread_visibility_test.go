package threadrepo

import (
	"context"
	"fmt"
	"testing"

	"gorm.io/gorm"

	communitymodel "github.com/sunibgram/domain/model/community"
	threadmodel "github.com/sunibgram/domain/model/thread"
	"github.com/sunibgram/infrastructure/testdb"
)

func mustExec(t *testing.T, db *gorm.DB, query string, args ...any) {
	t.Helper()
	if err := db.Exec(query, args...).Error; err != nil {
		t.Fatalf("%s: %v", query, err)
	}
}

func addUser(t *testing.T, db *gorm.DB, id uint, private bool) {
	t.Helper()
	mustExec(t, db, "INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (?, ?, ?, ?, 'x', 1)",
		id, fmt.Sprintf("User %d", id), fmt.Sprintf("user%d", id), fmt.Sprintf("user%d@binus.ac.id", id))
	mustExec(t, db, "INSERT INTO user_settings (user_id, is_private) VALUES (?, ?)", id, private)
}

func addPost(t *testing.T, db *gorm.DB, post threadmodel.Thread) uint {
	t.Helper()
	if post.Type == "" {
		post.Type = threadmodel.ThreadTypePost
	}
	if err := db.Create(&post).Error; err != nil {
		t.Fatal(err)
	}
	return post.ThreadID
}

func TestWhoCanSeeAPost(t *testing.T) {
	db, c := testdb.Open(t)
	repo := NewThreadRepository(db, db, c)

	const (
		author, privateAuthor, follower, stranger, blocked, muter, member, reposter, banned = 101, 102, 103, 104, 105, 106, 107, 108, 109
	)
	for id := uint(author); id <= banned; id++ {
		addUser(t, db, id, id == privateAuthor)
	}
	mustExec(t, db, "INSERT INTO user_relationships (follower_id, following_id, created_at) VALUES (?, ?, now()), (?, ?, now())", follower, privateAuthor, reposter, privateAuthor)
	mustExec(t, db, "INSERT INTO user_blocks (blocker_id, blocked_id, created_at) VALUES (?, ?, now())", author, blocked)
	mustExec(t, db, "INSERT INTO notification_user_mutes (user_id, muted_user_id, created_at) VALUES (?, ?, now())", muter, author)
	club := communitymodel.Community{Name: "Private club", UserID: author, Visibility: communitymodel.CommunityVisibilityPrivate}
	if err := db.Create(&club).Error; err != nil {
		t.Fatal(err)
	}
	for _, id := range []uint{member, reposter, author} {
		mustExec(t, db, "INSERT INTO community_members (community_id, user_id, role, joined_at) VALUES (?, ?, 'MEMBER', now())", club.CommunityID, id)
	}

	square := communitymodel.Community{Name: "Open square", UserID: author, Visibility: communitymodel.CommunityVisibilityPublic}
	if err := db.Create(&square).Error; err != nil {
		t.Fatal(err)
	}
	for _, id := range []uint{square.CommunityID, club.CommunityID} {
		mustExec(t, db, "INSERT INTO community_bans (community_id, user_id, banned_by) VALUES (?, ?, ?)", id, banned, author)
	}

	public := addPost(t, db, threadmodel.Thread{UserID: author, Content: "public"})
	private := addPost(t, db, threadmodel.Thread{UserID: privateAuthor, Content: "private"})
	clubPost := addPost(t, db, threadmodel.Thread{UserID: author, CommunityID: &club.CommunityID, Content: "club"})
	squarePost := addPost(t, db, threadmodel.Thread{UserID: author, CommunityID: &square.CommunityID, Content: "square"})
	ownSquarePost := addPost(t, db, threadmodel.Thread{UserID: banned, CommunityID: &square.CommunityID, Content: "mine"})
	repost := func(original uint) uint {
		return addPost(t, db, threadmodel.Thread{UserID: reposter, Type: threadmodel.ThreadTypeRepost, OriginalThreadID: &original})
	}
	publicRepost, privateRepost, clubRepost, squareRepost := repost(public), repost(private), repost(clubPost), repost(squarePost)

	cases := []struct {
		name   string
		viewer uint
		post   uint
		want   bool
	}{
		{"anyone sees a public post", stranger, public, true},
		{"guest sees a public post", 0, public, true},
		{"blocked person does not", blocked, public, false},
		{"person who muted the author does not", muter, public, false},
		{"stranger does not see a private account", stranger, private, false},
		{"guest does not see a private account", 0, private, false},
		{"follower sees a private account", follower, private, true},
		{"private author sees their own post", privateAuthor, private, true},
		{"stranger does not see a private community", stranger, clubPost, false},
		{"member sees a private community", member, clubPost, true},
		{"anyone sees a repost of a public post", stranger, publicRepost, true},
		{"blocked person does not see it through a repost", blocked, publicRepost, false},
		{"stranger does not see a private account through a repost", stranger, privateRepost, false},
		{"follower sees it through a repost", follower, privateRepost, true},
		{"stranger does not see a private community through a repost", stranger, clubRepost, false},
		{"member sees it through a repost", member, clubRepost, true},
		{"stranger sees a public community", stranger, squarePost, true},
		{"banned person does not", banned, squarePost, false},
		{"banned person does not see it through a repost", banned, squareRepost, false},
		{"banned person keeps their own post", banned, ownSquarePost, true},
		{"others still see it", stranger, ownSquarePost, true},
		{"banned person sees the same author elsewhere", banned, public, true},
	}
	for _, tc := range cases {
		got, err := repo.CanSee(tc.viewer, tc.post)
		if err != nil {
			t.Fatal(err)
		}
		if got != tc.want {
			t.Errorf("%s: got %v, want %v", tc.name, got, tc.want)
		}
	}

	if page, err := repo.FindAround(context.Background(), member, clubPost); err != nil || len(page.Threads) != 1 {
		t.Errorf("a member must be able to open a private community post, got %v %v", page, err)
	}
	if page, err := repo.FindAround(context.Background(), stranger, clubPost); err != nil || len(page.Threads) != 0 {
		t.Errorf("a stranger must not be able to open a private community post, got %v %v", page, err)
	}
	for _, tc := range []struct {
		name         string
		viewer, post uint
		want         string
	}{
		{"a private account", stranger, private, "private"},
		{"a private account through a repost", stranger, privateRepost, "private"},
		{"a private community", stranger, clubPost, "members"},
		{"a public community that banned them", banned, squarePost, "banned"},
		{"a private community that banned them", banned, clubPost, "banned"},
		{"a muted author", muter, public, "muted"},
		{"a block is not mentioned", blocked, public, ""},
		{"a post that is gone", stranger, 99999, ""},
	} {
		why, err := repo.WhyHidden(tc.viewer, tc.post)
		if err != nil {
			t.Fatal(err)
		}
		if got := why; (got == nil) != (tc.want == "") || (got != nil && got.Reason != tc.want) {
			t.Errorf("%s: got %+v, want %q", tc.name, got, tc.want)
		}
	}
	if _, err := repo.FindVisible(stranger, privateRepost); err == nil || err.Error() != "thread not found" {
		t.Errorf("acting on a hidden post must say thread not found, got %v", err)
	}
}
