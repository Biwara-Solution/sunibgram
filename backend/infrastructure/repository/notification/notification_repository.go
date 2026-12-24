package notificationrepo

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"time"

	"gorm.io/gorm"

	notificationmodel "github.com/sunibgram/domain/model/notification"
	notificationrepoiface "github.com/sunibgram/domain/repository/notification"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
	threadrepo "github.com/sunibgram/infrastructure/repository/thread"
)

const newMax = 100

type notificationRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
}

func NewNotificationRepository(writeDB, readDB *gorm.DB) notificationrepoiface.INotificationRepository {
	return &notificationRepository{writeDB: writeDB, readDB: readDB}
}

// wantsSQL is false when the reader muted the other person, when one of the two blocked the other, or
// when the other person is leaving.
func wantsSQL(reader, other string) string {
	return fmt.Sprintf(`NOT EXISTS (SELECT 1 FROM notification_user_mutes m WHERE m.user_id = %[1]s AND m.muted_user_id = %[2]s)
		AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE (b.blocker_id = %[1]s AND b.blocked_id = %[2]s) OR (b.blocker_id = %[2]s AND b.blocked_id = %[1]s))
		AND %[3]s`, reader, other, infrarepoShared.NotLeaving(other))
}

func (r *notificationRepository) Save(kind string, senderID, referenceID uint, recipientIDs []uint) ([]uint, error) {
	if len(recipientIDs) == 0 {
		return nil, nil
	}
	conflict := `(recipient_user_id, type, reference_id, sender_user_id) WHERE type NOT IN ('like', 'repost')`
	if kind == notificationmodel.TypeLike || kind == notificationmodel.TypeRepost {
		conflict = `(recipient_user_id, type, reference_id) WHERE type IN ('like', 'repost')`
	}
	var notified []uint
	// Editing a post looks for mentions again. People who were already told keep the row they have.
	err := r.writeDB.Raw(`INSERT INTO notifications (type, sender_user_id, recipient_user_id, reference_id, created_at)
		SELECT @type, @sender, u.user_id, @ref, now() FROM users u
		WHERE u.user_id IN @to AND u.user_id <> @sender AND `+wantsSQL("u.user_id", "@sender")+`
			AND NOT (@type = 'like' AND EXISTS (SELECT 1 FROM user_settings s WHERE s.user_id = u.user_id AND NOT s.like_notices))
		ORDER BY u.user_id
		ON CONFLICT `+conflict+` DO UPDATE SET sender_user_id = EXCLUDED.sender_user_id, created_at = EXCLUDED.created_at
			WHERE notifications.type <> 'mention'
		RETURNING recipient_user_id`,
		sql.Named("type", kind), sql.Named("sender", senderID), sql.Named("ref", referenceID), sql.Named("to", recipientIDs)).
		Scan(&notified).Error
	return notified, err
}

const saveEventNotice = `INSERT INTO notifications (type, sender_user_id, recipient_user_id, event_id, created_at)
	SELECT @type, organiser, recipient, event, now() FROM found
	ON CONFLICT (event_id, type, recipient_user_id) WHERE event_id IS NOT NULL DO UPDATE SET created_at = EXCLUDED.created_at
	RETURNING recipient_user_id`

func (r *notificationRepository) SaveAboutEvent(kind, eventID string) ([]uint, error) {
	found := `SELECT e.user_id AS organiser, e.user_id AS recipient, e.id AS event FROM events e WHERE e.id = @event`
	if kind == notificationmodel.TypeEventCancelled {
		found = `SELECT e.user_id AS organiser, p.user_id AS recipient, e.id AS event
			FROM events e JOIN event_participants p ON p.event_id = e.id WHERE e.id = @event AND p.user_id <> e.user_id`
	}
	var notified []uint
	err := r.writeDB.Raw("WITH found AS ("+found+") "+saveEventNotice, sql.Named("event", eventID), sql.Named("type", kind)).Scan(&notified).Error
	return notified, err
}

func (r *notificationRepository) SavePostRemoved(reportID string) ([]uint, error) {
	var notified []uint
	err := r.writeDB.Raw(`INSERT INTO notifications (type, sender_user_id, recipient_user_id, report_id, created_at)
		SELECT @type, r.reported_user_id, r.reported_user_id, r.id, now() FROM reports r
		WHERE r.id = @report AND r.reported_user_id IS NOT NULL RETURNING recipient_user_id`,
		sql.Named("type", notificationmodel.TypePostRemoved), sql.Named("report", reportID)).Scan(&notified).Error
	return notified, err
}

func (r *notificationRepository) SaveEventReminders(ctx context.Context) ([]uint, error) {
	var notified []uint
	err := r.writeDB.WithContext(ctx).Raw(`WITH found AS (
		UPDATE event_participants p SET reminded_for = e.start_time FROM events e
		WHERE e.id = p.event_id AND e.status = 'approved' AND e.start_time > now() AND e.start_time <= now() + interval '1 day'
			AND p.joined_at < e.start_time - interval '1 day' AND p.reminded_for IS DISTINCT FROM e.start_time
		RETURNING e.user_id AS organiser, p.user_id AS recipient, e.id AS event) `+saveEventNotice,
		sql.Named("type", notificationmodel.TypeEventReminder)).Scan(&notified).Error
	return notified, err
}

// itemsSQL reads the rows of reader @v. The actor of a like or repost is the newest person who
// still likes or reposts the post, so an undone like is never shown. OFFSET 0 makes Postgres look up
// one row at a time. Without it, it reads all followers of the reader and all photos of the app first.
var itemsSQL = `FROM notifications n
	LEFT JOIN user_settings mine ON mine.user_id = @v
	JOIN users actor ON actor.user_id = CASE n.type
		WHEN 'like' THEN (SELECT l.user_id FROM likes l
			WHERE l.thread_id = n.reference_id AND l.user_id <> @v AND ` + wantsSQL("@v", "l.user_id") + ` ORDER BY l.created_at DESC LIMIT 1)
		WHEN 'repost' THEN (SELECT p.user_id FROM threads p
			WHERE p.original_thread_id = n.reference_id AND p.type = 'REPOST' AND p.user_id <> @v AND ` + wantsSQL("@v", "p.user_id") + ` ORDER BY p.created_at DESC LIMIT 1)
		ELSE n.sender_user_id END
	LEFT JOIN LATERAL (@post) post ON n.type IN ('like', 'repost', 'comment', 'mention', 'quote')
	LEFT JOIN community_events event ON n.type IN ('community_event_invite', 'community_event_mention') AND event.id = n.reference_id
	LEFT JOIN communities community ON n.type IN ('community_request', 'community_accepted') AND community.community_id = n.reference_id
	LEFT JOIN events campus ON campus.id = n.event_id
	LEFT JOIN reports removed ON removed.id = n.report_id
	LEFT JOIN violations reason ON reason.id = removed.violation_id
	WHERE n.recipient_user_id = @v AND (n.event_id IS NOT NULL OR ` + wantsSQL("@v", "actor.user_id") + `) AND CASE n.type
		WHEN 'event_reminder' THEN campus.status = 'approved'
			AND EXISTS (SELECT 1 FROM event_participants p WHERE p.event_id = n.event_id AND p.user_id = @v)
		WHEN 'event_cancelled' THEN campus.status = 'cancelled'
		WHEN 'event_approved' THEN campus.status = 'approved'
		WHEN 'event_revision' THEN campus.status = 'revision'
		WHEN 'event_declined' THEN campus.status = 'declined'
		WHEN 'follow' THEN EXISTS (SELECT 1 FROM user_relationships f WHERE f.follower_id = n.sender_user_id AND f.following_id = @v OFFSET 0)
		WHEN 'follow_request' THEN EXISTS (SELECT 1 FROM follow_requests f WHERE f.requester_id = n.sender_user_id AND f.target_id = @v)
		WHEN 'community_request' THEN EXISTS (SELECT 1 FROM community_requests q
			WHERE q.community_id = n.reference_id AND q.user_id = n.sender_user_id AND q.status = 'PENDING')
			AND EXISTS (SELECT 1 FROM community_members cm WHERE cm.community_id = n.reference_id AND cm.user_id = @v AND cm.role = 'ADMIN')
		WHEN 'follow_accepted' THEN true
		WHEN 'post_removed' THEN true
		WHEN 'like' THEN post.thread_id IS NOT NULL AND COALESCE(mine.like_notices, true)
		ELSE COALESCE(post.thread_id, event.id, community.community_id) IS NOT NULL END`

func (r *notificationRepository) items(ctx context.Context, readerID uint, columns, more string, args ...any) *gorm.DB {
	post := threadrepo.ApplyThreadVisibility(r.readDB.Table("threads"), &readerID).
		Where("threads.thread_id = n.reference_id").
		Select("threads.thread_id, threads.content, threads.like_count, threads.repost_count")
	args = append(args, sql.Named("v", readerID), sql.Named("post", post))
	return r.readDB.WithContext(ctx).Raw("SELECT "+columns+" "+itemsSQL+more, args...)
}

func (r *notificationRepository) List(ctx context.Context, readerID uint, types []string, cursor string, newSince time.Time, limit int) (notificationmodel.Page, error) {
	page := notificationmodel.Page{NewSince: newSince}
	if newSince.IsZero() {
		var err error
		if page.NewSince, err = r.readAt(ctx, readerID); err != nil {
			return page, err
		}
	}
	more, args := "", []any{sql.Named("limit", limit+1), sql.Named("since", page.NewSince)}
	if len(types) > 0 {
		more += " AND n.type IN @types"
		args = append(args, sql.Named("types", types))
	}
	if cursor != "" {
		at, id, err := infrarepoShared.DecodeCursor(cursor)
		if err != nil {
			return page, err
		}
		more += " AND (n.created_at, n.id) < (@at, @id)"
		args = append(args, sql.Named("at", at), sql.Named("id", id))
	}
	err := r.items(ctx, readerID, `n.id, n.type, n.reference_id, n.created_at,
		n.created_at > @since AS is_new,
		actor.user_id AS actor_id, CASE WHEN actor.delete_after IS NULL THEN actor.user_name ELSE '' END AS actor_name,
		(SELECT p.avatar_object_name FROM user_profiles p WHERE p.user_id = actor.user_id AND actor.delete_after IS NULL LIMIT 1) AS actor_avatar,
		EXISTS (SELECT 1 FROM user_settings s WHERE s.user_id = actor.user_id AND s.is_private) AS actor_private,
		EXISTS (SELECT 1 FROM user_relationships f WHERE f.follower_id = @v AND f.following_id = actor.user_id OFFSET 0) AS is_following,
		GREATEST(0, CASE n.type
			WHEN 'like' THEN post.like_count - 1 - (SELECT count(*) FROM likes l WHERE l.thread_id = n.reference_id AND l.user_id = @v)
			WHEN 'repost' THEN post.repost_count - 1 - (SELECT count(*) FROM threads p WHERE p.original_thread_id = n.reference_id AND p.type = 'REPOST' AND p.user_id = @v)
			ELSE 0 END) AS others,
		COALESCE(post.content, removed.post_text) AS text,
		post.thread_id IS NOT NULL AND EXISTS (SELECT 1 FROM thread_media m WHERE m.thread_id = post.thread_id OFFSET 0) AS has_media,
		COALESCE(event.title, community.name, campus.title, reason.name) AS title, n.event_id, campus.start_time AS event_start`,
		more+" ORDER BY n.created_at DESC, n.id DESC LIMIT @limit", args...).Scan(&page.Items).Error
	if err != nil || len(page.Items) <= limit {
		return page, err
	}
	last := page.Items[limit-1]
	page.Items, page.NextCursor = page.Items[:limit], infrarepoShared.EncodeCursor(last.CreatedAt, last.ID)
	return page, nil
}

// readAt is zero for someone who never opened Activity and has no settings yet.
func (r *notificationRepository) readAt(ctx context.Context, readerID uint) (time.Time, error) {
	var at []time.Time
	err := r.readDB.WithContext(ctx).Table("user_settings").Where("user_id = ?", readerID).Pluck("activity_read_at", &at).Error
	if err != nil || len(at) == 0 {
		return time.Time{}, err
	}
	return at[0], nil
}

func (r *notificationRepository) CountNew(ctx context.Context, readerID uint) (int, error) {
	since, err := r.readAt(ctx, readerID)
	if err != nil {
		return 0, err
	}
	var ids []uint
	err = r.items(ctx, readerID, "n.id", " AND n.created_at > @since LIMIT @limit",
		sql.Named("since", since), sql.Named("limit", newMax)).Scan(&ids).Error
	return len(ids), err
}

func (r *notificationRepository) MarkRead(ctx context.Context, readerID uint) error {
	return r.writeDB.WithContext(ctx).Exec(`INSERT INTO user_settings (user_id, activity_read_at) VALUES (?, now())
		ON CONFLICT (user_id) DO UPDATE SET activity_read_at = EXCLUDED.activity_read_at`, readerID).Error
}

func (r *notificationRepository) Delete(id, readerID uint) error {
	result := r.writeDB.Exec("DELETE FROM notifications WHERE id = ? AND recipient_user_id = ?", id, readerID)
	if result.Error == nil && result.RowsAffected == 0 {
		return errors.New("notification not found")
	}
	return result.Error
}
