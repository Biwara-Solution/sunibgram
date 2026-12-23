package bookmarkcollectionrepo_test

import (
	"testing"
	"time"

	bookmarkmodel "github.com/sunibgram/domain/model/bookmark"
	bookmarkcollectionmodel "github.com/sunibgram/domain/model/bookmark_collection"
	bookmarkrepo "github.com/sunibgram/infrastructure/repository/bookmark"
	bookmarkcollectionrepo "github.com/sunibgram/infrastructure/repository/bookmark_collection"
	"github.com/sunibgram/infrastructure/testdb"
)

// The number on a collection stays right when a post leaves it by another way than its own button.
func TestCollectionCountFollowsSavedPosts(t *testing.T) {
	db, c := testdb.Open(t)
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	must(db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (1, 'A', 'a', 'a@test', '', (SELECT min(role_id) FROM roles))").Error)
	must(db.Exec("INSERT INTO threads (thread_id, user_id, content) SELECT i, 1, 'post' FROM generate_series(1, 3) i").Error)
	saved := bookmarkrepo.NewBookmarkRepository(db, db, c)
	repo := bookmarkcollectionrepo.NewBookmarkCollectionRepository(db, db)
	collection := &bookmarkcollectionmodel.BookmarkCollection{UserID: 1, Name: "Study"}
	must(repo.Create(collection))
	for id := uint(1); id <= 3; id++ {
		must(saved.Save(&bookmarkmodel.Bookmark{UserID: 1, ThreadID: id}))
		for range 2 {
			must(repo.AddItem(&bookmarkcollectionmodel.BookmarkCollectionItem{CollectionID: collection.ID, UserID: 1, ThreadID: id, CreatedAt: time.Now()}))
		}
	}
	check := func(when string, count int, has bool) {
		t.Helper()
		list, err := repo.FindByUserID(1, 1)
		must(err)
		if len(list) != 1 || list[0].ItemCount != count || list[0].HasPost != has {
			t.Errorf("%s: want %d posts and post 1 = %v, got %+v", when, count, has, list)
		}
	}
	check("three posts, each added twice", 3, true)
	must(db.Exec("DELETE FROM threads WHERE thread_id = 3").Error)
	check("the author deleted one", 2, true)
	must(saved.Delete(1, 1))
	check("one was taken out of Saved", 1, false)
	must(repo.RemoveItem(collection.ID, 2))
	check("one was taken out of the collection", 0, false)
	if n, err := repo.CountSaved(1); err != nil || n != 1 {
		t.Errorf("want 1 saved post, got %d (%v)", n, err)
	}
}
