package threadmediarepo_test

import (
	"testing"

	threadmediarepo "github.com/sunibgram/infrastructure/repository/thread_media"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestPhotosComeOnceAndInOrder(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadmediarepo.NewThreadMediaRepository(db, db, c)
	for _, sql := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (1, 'A', 'a', 'a@binus.ac.id', 'x', 1)",
		"INSERT INTO threads (thread_id, user_id, content) VALUES (1, 1, 'question')",
		"INSERT INTO thread_media (media_id, thread_id, object_name) VALUES (2, 1, 'post/second.jpg'), (1, 1, 'post/first.jpg')",
	} {
		if err := db.Exec(sql).Error; err != nil {
			t.Fatal(err)
		}
	}
	// The second read comes from the cache.
	for _, from := range []string{"database", "cache"} {
		media, err := repo.FindByThreadIDs([]uint{1, 1})
		if err != nil {
			t.Fatal(err)
		}
		if len(media) != 2 || media[0].MediaID != 1 || media[1].MediaID != 2 {
			t.Errorf("from the %s: want photos 1 and 2 once each, got %+v", from, media)
		}
	}
}
