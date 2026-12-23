package explorerepo_test

import (
	"context"
	"fmt"
	"reflect"
	"testing"

	explorerepo "github.com/sunibgram/infrastructure/repository/explore"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestSearchSuggestions(t *testing.T) {
	db, c := testdb.Open(t)
	exec := func(sql string, args ...any) {
		t.Helper()
		if err := db.Exec(sql, args...).Error; err != nil {
			t.Fatal(err)
		}
	}
	for id, name := range []string{"", "Viewer", "Rina", "Private Person", "Budi"} {
		if id == 0 {
			continue
		}
		exec("INSERT INTO users (user_id, name, user_name, email, password, role_id, created_at) VALUES (?, ?, ?, ?, 'x', 1, now() + ? * interval '1 second')", id, name, fmt.Sprintf("u%d", id), fmt.Sprintf("u%d@binus.ac.id", id), id)
		exec("INSERT INTO user_settings (user_id, is_private) VALUES (?, ?)", id, id == 3)
	}
	exec("INSERT INTO user_profiles (user_id, bio) VALUES (4, 'Friend of Rina')")
	for minutes, p := range []struct {
		author int
		text   string
	}{{2, "old thesis tips"}, {2, "a new thesis"}, {4, "old thesis tips"}, {3, "secret thesis"}, {4, "lunch"}} {
		exec("INSERT INTO threads (user_id, content, created_at) VALUES (?, ?, now() + ? * interval '1 minute')", p.author, p.text, minutes)
	}
	viewer := uint(1)
	repo := explorerepo.NewExploreRepository(db, c)

	result, err := repo.ExploreSearch(context.Background(), "THESIS", &viewer, 1, 20)
	if err != nil {
		t.Fatal(err)
	}
	texts := []string{}
	for _, post := range result.Threads {
		texts = append(texts, post.Content)
	}
	if want := []string{"old thesis tips", "a new thesis"}; !reflect.DeepEqual(texts, want) {
		t.Errorf("posts: got %v, want each text once, newest first, nothing private: %v", texts, want)
	}

	people, err := repo.FindPeople(context.Background(), "rina", viewer, 1, 20)
	if err != nil {
		t.Fatal(err)
	}
	names := []string{}
	for _, person := range people {
		names = append(names, person.Name)
	}
	if want := []string{"Budi", "Rina"}; !reflect.DeepEqual(names, want) {
		t.Errorf("people: got %v, want the match by bio and by name %v", names, want)
	}
}
