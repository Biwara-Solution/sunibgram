package scheduler

import (
	"context"
	"errors"
	"slices"
	"sync"
	"testing"
	"time"

	chatrepo "github.com/sunibgram/infrastructure/repository/chat"
	"github.com/sunibgram/infrastructure/testdb"
)

type bucket struct {
	mu      sync.Mutex
	broken  string
	deleted []string
}

func (b *bucket) Delete(_ context.Context, name string) error {
	if name == b.broken {
		return errors.New("storage does not answer")
	}
	b.mu.Lock()
	defer b.mu.Unlock()
	b.deleted = append(b.deleted, name)
	return nil
}

// Every way a file loses its row must end with the file gone, also when nobody thought of files.
func TestFilesGoWithTheirRows(t *testing.T) {
	db, _ := testdb.Open(t)
	run := func(sql string) {
		t.Helper()
		if err := db.Exec(sql).Error; err != nil {
			t.Fatalf("%v\n%s", err, sql)
		}
	}
	run(`INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', 'x', 1 FROM generate_series(1, 2) i`)
	run(`INSERT INTO user_profiles (user_id, avatar_object_name, banner_object_name) VALUES (1, 'avatar/old.jpg', 'banner/stays.jpg')`)
	run(`INSERT INTO communities (community_id, user_id, name, banner_object_name) VALUES (1, 1, 'Club', 'community-banner/1.jpg')`)
	run(`INSERT INTO threads (thread_id, user_id, community_id, type, content, created_at) VALUES (1, 1, NULL, 'POST', 'a', now()), (2, 2, 1, 'POST', 'b', now())`)
	run(`INSERT INTO thread_media (thread_id, object_name) VALUES (1, 'post/1.jpg'), (2, 'post/2.jpg')`)
	run(`INSERT INTO thread_polls (poll_id, thread_id, question, ends_at) VALUES (1, 1, '?', now())`)
	run(`INSERT INTO thread_poll_options (poll_id, label, object_name, position) VALUES (1, 'a', 'poll/1.jpg', 0), (1, 'b', NULL, 1)`)
	run(`INSERT INTO events (id, user_id, title, status, start_time, end_time, docs) VALUES ('e', 1, 'E', 'approved', now(), now(), '[{"object_name":"document-event/old.pdf"}]')`)
	run(`INSERT INTO chat_rooms (room_id, type, name, avatar_url) VALUES (1, 'group', 'G', 'https://files.test/group-avatar/1.jpg')`)
	run(`INSERT INTO chats (chat_id, room_id, sender_id, message, gif_url, created_at) VALUES (1, 1, 1, 'secret', 'https://gif.test/1', now()), (2, 1, 1, 'x', NULL, now())`)
	run(`INSERT INTO chat_media (chat_id, object_name, media_type) VALUES (1, 'chat/unsent.jpg', 'image/jpeg'), (2, 'chat/group.jpg', 'image/jpeg')`)

	if err := chatrepo.NewChatRepository(db, db).SoftDelete(1); err != nil {
		t.Fatal(err)
	}
	var left int
	db.Raw("SELECT count(*) FROM chats WHERE chat_id = 1 AND (message IS NOT NULL OR gif_url IS NOT NULL)").Scan(&left)
	if left != 0 {
		t.Error("an unsent message keeps its text")
	}
	run("UPDATE user_profiles SET avatar_object_name = 'avatar/new.jpg', bio = 'hi'")
	run("DELETE FROM threads WHERE thread_id = 1")
	run("DELETE FROM communities")
	run("DELETE FROM chat_rooms")
	run(`UPDATE events SET docs = '[{"object_name":"document-event/new.pdf"}]'`)

	store := &bucket{broken: "poll/1.jpg"}
	job := DeletedFiles(db, store)
	if err := job.Run(context.Background()); err == nil {
		t.Error("the error of storage is lost")
	}
	store.broken = ""
	if err := job.Run(context.Background()); err != nil {
		t.Fatal(err)
	}
	slices.Sort(store.deleted)
	want := []string{"avatar/old.jpg", "chat/group.jpg", "chat/unsent.jpg", "community-banner/1.jpg", "document-event/old.pdf",
		"group-avatar/1.jpg", "poll/1.jpg", "post/1.jpg", "post/2.jpg"}
	if !slices.Equal(store.deleted, want) {
		t.Errorf("deleted\n%v, want\n%v", store.deleted, want)
	}
}

// A new column with the name of a file needs a trigger too.
func TestEveryFileColumnIsWatched(t *testing.T) {
	db, _ := testdb.Open(t)
	var missing []string
	if err := db.Raw(`SELECT c.table_name || '.' || c.column_name FROM information_schema.columns c
		WHERE c.table_schema = current_schema() AND c.table_name <> 'deleted_files' AND (c.column_name LIKE '%object_name%' OR c.column_name = 'docs')
		AND NOT EXISTS (SELECT 1 FROM pg_trigger g WHERE g.tgrelid = (quote_ident(c.table_schema) || '.' || quote_ident(c.table_name))::regclass
			AND pg_get_triggerdef(g.oid) LIKE '%' || c.column_name || '%')`).Scan(&missing).Error; err != nil {
		t.Fatal(err)
	}
	if len(missing) > 0 {
		t.Errorf("files of these columns are never deleted: %v", missing)
	}
}

func TestPanicStaysInItsJob(t *testing.T) {
	db, _ := testdb.Open(t)
	if ran, err := runOnce(context.Background(), db, Job{Name: "x", Period: Weekly, Run: func(context.Context) error { panic("broken") }}, time.Now()); err == nil || ran {
		t.Errorf("ran %v, error %v", ran, err)
	}
}
