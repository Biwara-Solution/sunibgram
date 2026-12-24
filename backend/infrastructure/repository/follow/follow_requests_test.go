package followrepo_test

import (
	"context"
	"slices"
	"testing"

	followuc "github.com/sunibgram/application/usecase/follow"
	usersettingsuc "github.com/sunibgram/application/usecase/user_settings"
	followrepo "github.com/sunibgram/infrastructure/repository/follow"
	userrepo "github.com/sunibgram/infrastructure/repository/user"
	userblockrepo "github.com/sunibgram/infrastructure/repository/user_block"
	usersettingsrepo "github.com/sunibgram/infrastructure/repository/user_settings"
	"github.com/sunibgram/infrastructure/testdb"
)

// A private account decides who follows it.
func TestFollowingAPrivateAccount(t *testing.T) {
	db, c := testdb.Open(t)
	const private, asks, asksToo, stranger = 1, 2, 3, 4
	for _, sql := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1,4) i",
		"INSERT INTO user_settings (user_id, is_private) VALUES (1, true)",
	} {
		if err := db.Exec(sql).Error; err != nil {
			t.Fatal(err)
		}
	}
	repo := followrepo.NewFollowRepository(db, db, c)
	settingsRepo := usersettingsrepo.NewUserSettingsRepository(db, db, c)
	follows := followuc.NewFollowService(repo, userrepo.NewUserRepository(db, db, c), userblockrepo.NewUserBlockRepository(db, db, c), settingsRepo, nil)
	settings := usersettingsuc.NewUserSettingsService(settingsRepo, follows, repo)

	state := func(when string, followers int, waiting ...uint) {
		t.Helper()
		stat, err := repo.GetStat(private)
		if err != nil || stat.FollowerCount != followers {
			t.Errorf("%s: %+v followers, want %d (%v)", when, stat, followers, err)
		}
		ids, err := repo.RequesterIDs(private)
		slices.Sort(ids)
		if err != nil || !slices.Equal(ids, waiting) {
			t.Errorf("%s: %v wait, want %v (%v)", when, ids, waiting, err)
		}
	}
	ask := func(who uint) {
		t.Helper()
		if requested, err := follows.Follow(who, private); err != nil || !requested {
			t.Errorf("person %d: requested = %v, %v", who, requested, err)
		}
	}

	ask(asks)
	ask(asks)
	ask(asksToo)
	state("after asking", 0, asks, asksToo)
	if _, _, err := follows.GetFollowers(asks, private, 1, 20); err == nil {
		t.Error("someone who waits can read who follows a private account")
	}
	if err := follows.AcceptRequest(private, stranger); err == nil {
		t.Error("accepted someone who never asked")
	}

	if err := follows.AcceptRequest(private, asks); err != nil {
		t.Error(err)
	}
	state("after accepting one", 1, asksToo)
	if users, _, err := follows.GetFollowers(asks, private, 1, 20); err != nil || len(users) != 1 {
		t.Errorf("a follower sees %d followers (%v)", len(users), err)
	}
	if _, err := follows.Follow(asks, private); err == nil {
		t.Error("a follower could ask again")
	}

	if err := follows.Unfollow(asksToo, private); err != nil {
		t.Errorf("take back a request: %v", err)
	}
	state("after taking back", 1)

	ask(asksToo)
	if err := settings.UpdateUserSetting(context.Background(), private, false); err != nil {
		t.Error(err)
	}
	state("after going public", 2)
	if requested, err := follows.Follow(stranger, private); err != nil || requested {
		t.Errorf("public account: requested = %v, %v", requested, err)
	}
	state("public follow", 3)
}
