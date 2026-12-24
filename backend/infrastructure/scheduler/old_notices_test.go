package scheduler_test

import (
	"context"
	"testing"

	"github.com/sunibgram/infrastructure/scheduler"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestOldNoticesGoButOpenRequestsStay(t *testing.T) {
	db, _ := testdb.Open(t)
	for _, sql := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 2) i",
		`INSERT INTO notifications (id, type, sender_user_id, recipient_user_id, reference_id, created_at) VALUES
			(1, 'comment', 1, 2, 1, now() - interval '181 days'), (2, 'comment', 1, 2, 2, now() - interval '179 days'),
			(3, 'follow_request', 1, 2, 1, now() - interval '400 days'), (4, 'community_request', 1, 2, 1, now() - interval '400 days')`,
	} {
		if err := db.Exec(sql).Error; err != nil {
			t.Fatal(err)
		}
	}
	if err := scheduler.OldNotices(db).Run(context.Background()); err != nil {
		t.Fatal(err)
	}
	var left string
	if err := db.Raw("SELECT string_agg(id::text, ' ' ORDER BY id) FROM notifications").Scan(&left).Error; err != nil {
		t.Fatal(err)
	}
	if left != "2 3 4" {
		t.Errorf("left %s, want 2 3 4", left)
	}
}
