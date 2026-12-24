package hashtagrepo_test

import (
	"context"
	"fmt"
	"testing"

	"github.com/google/uuid"

	hashtagrepo "github.com/sunibgram/infrastructure/repository/hashtag"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestTopics(t *testing.T) {
	db, c := testdb.Open(t)
	exec := func(sql string, args ...any) {
		t.Helper()
		if err := db.Exec(sql, args...).Error; err != nil {
			t.Fatal(err)
		}
	}
	for id := 1; id <= 4; id++ {
		exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (?, 'P', ?, ?, 'x', 1)", id, fmt.Sprintf("u%d", id), fmt.Sprintf("u%d@binus.ac.id", id))
	}
	exec("INSERT INTO faculties (faculty_id, faculty_name) VALUES (901, 'Design')")
	exec("INSERT INTO user_faculties (user_id, faculty_id) VALUES (1, 901), (2, 901)")
	exec("INSERT INTO user_settings (user_id, is_private) VALUES (4, true)")
	exec("INSERT INTO communities (community_id, user_id, name, visibility) VALUES (1, 1, 'Closed', 'PRIVATE')")
	ctx := context.Background()
	repo := hashtagrepo.NewHashtagRepository(db, db, c)

	id := 0
	post := func(author, hoursAgo int, community any, tags ...string) {
		t.Helper()
		id++
		exec("INSERT INTO threads (thread_id, user_id, community_id, content, created_at) VALUES (?, ?, ?, 'x', now() - ? * interval '1 hour')", id, author, community, hoursAgo)
		ids, err := repo.UpsertHashtags(ctx, tags)
		if err != nil {
			t.Fatal(err)
		}
		all := []uuid.UUID{}
		for _, tag := range ids {
			all = append(all, tag)
		}
		if err := repo.SetForThread(ctx, uint(id), all); err != nil {
			t.Fatal(err)
		}
	}
	post(1, 1, nil, "thesis", "alone")
	post(2, 1, nil, "thesis")
	post(3, 1, nil, "thesis", "lunch")
	post(1, 2, nil, "alone")
	post(2, 2, nil, "lunch")
	post(4, 1, nil, "lunch", "hidden")
	post(3, 1, 1, "lunch", "hidden")
	post(1, 50, nil, "exam")
	post(3, 50, nil, "exam")

	got, err := repo.Topics(ctx)
	if err != nil {
		t.Fatal(err)
	}
	// Today has two topics, so the week is shown. One person, a private account and a closed community do not count.
	want := "7 [{thesis 3 Design} {exam 2 } {lunch 2 }]"
	if s := fmt.Sprint(got.Days, " ", got.Items); s != want {
		t.Errorf("got %s, want %s", s, want)
	}

	// An edit replaces the hashtags of a post.
	if err := repo.SetForThread(ctx, 1, nil); err != nil {
		t.Fatal(err)
	}
	var left int64
	db.Raw("SELECT count(*) FROM thread_hashtags WHERE thread_id = 1").Scan(&left)
	if left != 0 {
		t.Errorf("%d hashtags stay after they were removed", left)
	}
}
