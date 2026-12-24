package userrepo

import (
	"context"
	"database/sql"
	"errors"
	"time"

	"gorm.io/gorm"

	usermodel "github.com/sunibgram/domain/model/user"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

func (r *UserRepository) StartDeletion(userID uint, at time.Time, signOut func() error) ([]string, error) {
	return r.hide(userID, signOut, func(tx *gorm.DB) error {
		// An account that an admin closed stays closed.
		started := tx.Exec("UPDATE users SET delete_after = ? WHERE user_id = ? AND closed_at IS NULL", at, userID)
		if started.Error == nil && started.RowsAffected == 0 {
			return errors.New("user not found")
		}
		return started.Error
	})
}

func (r *UserRepository) CloseAccount(userID, adminID uint, reason string, signOut func() error) ([]string, error) {
	return r.hide(userID, signOut, func(tx *gorm.DB) error {
		closed := tx.Exec(`UPDATE users SET delete_after = '9999-01-01', closed_at = now(), closed_by = ?, closed_reason = ?
			WHERE user_id = ? AND delete_after IS NULL AND role_id <> (SELECT role_id FROM roles WHERE name = 'admin')`, adminID, reason, userID)
		if closed.Error == nil && closed.RowsAffected == 0 {
			return errors.New("this account cannot be closed")
		}
		return closed.Error
	})
}

func (r *UserRepository) ReopenAccount(userID uint) error {
	opened := r.writeDB.Exec(`UPDATE users SET delete_after = NULL, closed_at = NULL, closed_by = NULL, closed_reason = NULL
		WHERE user_id = ? AND closed_at IS NOT NULL AND delete_after > now()`, userID)
	if opened.Error != nil {
		return opened.Error
	}
	if opened.RowsAffected == 0 {
		return errors.New("this account is not closed")
	}
	r.invalidateUser(userID)
	infrarepoShared.ForgetPeopleLists(context.Background(), r.cache)
	return nil
}

// hide takes an account out of sight. Communities get another admin and events that others joined
// are cancelled.
func (r *UserRepository) hide(userID uint, signOut func() error, mark func(tx *gorm.DB) error) ([]string, error) {
	cancelled := []string{}
	err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		// Locks every admin, so two admins who leave at the same moment are checked one after the other.
		var admins []uint
		if err := tx.Raw(`SELECT user_id FROM users WHERE role_id = (SELECT role_id FROM roles WHERE name = 'admin')
			AND delete_after IS NULL ORDER BY user_id FOR UPDATE`).Scan(&admins).Error; err != nil {
			return err
		}
		if len(admins) == 1 && admins[0] == userID {
			return errors.New("you are the only admin of the app")
		}
		if err := mark(tx); err != nil {
			return err
		}
		if err := signOut(); err != nil {
			return err
		}
		if err := giveCommunitiesAnAdmin(tx, userID); err != nil {
			return err
		}
		return tx.Raw(`UPDATE events SET status = 'cancelled', updated_at = now()
			WHERE user_id = ? AND status = 'approved' AND end_time > now() AND participant_count > 0 RETURNING id`, userID).Scan(&cancelled).Error
	})
	if err != nil {
		return nil, err
	}
	r.invalidateUser(userID)
	infrarepoShared.ForgetPeopleLists(context.Background(), r.cache)
	return cancelled, nil
}

// giveCommunitiesAnAdmin picks the longest member where this person is the only admin that others can
// reach. Someone who is leaving too is picked only when nobody else is there.
func giveCommunitiesAnAdmin(tx *gorm.DB, userID uint) error {
	user := sql.Named("user", userID)
	if err := tx.Exec(`SELECT 1 FROM communities WHERE community_id IN (
		SELECT community_id FROM community_members WHERE user_id = @user AND role = 'ADMIN') ORDER BY community_id FOR UPDATE`, user).Error; err != nil {
		return err
	}
	return tx.Exec(`UPDATE community_members m SET role = 'ADMIN', admin_since = COALESCE(m.admin_since, now())
		FROM (
			SELECT DISTINCT ON (mine.community_id) mine.community_id, next.user_id
			FROM community_members mine JOIN community_members next ON next.community_id = mine.community_id AND next.user_id <> @user
			WHERE mine.user_id = @user AND mine.role = 'ADMIN' AND NOT EXISTS (
				SELECT 1 FROM community_members a WHERE a.community_id = mine.community_id AND a.role = 'ADMIN'
					AND a.user_id <> @user AND `+infrarepoShared.NotLeaving("a.user_id")+`)
			ORDER BY mine.community_id, `+infrarepoShared.NotLeaving("next.user_id")+` DESC, next.joined_at, next.user_id
		) heir
		WHERE m.community_id = heir.community_id AND m.user_id = heir.user_id`, user).Error
}

func (r *UserRepository) KeepAccount(userID uint) (bool, error) {
	kept := r.writeDB.Exec("UPDATE users SET delete_after = NULL WHERE user_id = ? AND closed_at IS NULL AND (delete_after IS NULL OR delete_after > now())", userID)
	if kept.Error != nil || kept.RowsAffected == 0 {
		return false, kept.Error
	}
	r.invalidateUser(userID)
	infrarepoShared.ForgetPeopleLists(context.Background(), r.cache)
	return true, nil
}

func (r *UserRepository) DueForDeletion(ctx context.Context) ([]usermodel.User, error) {
	var due []usermodel.User
	err := r.writeDB.WithContext(ctx).Where("delete_after <= now()").Order("delete_after, user_id").Find(&due).Error
	return due, err
}

const (
	// Communities and rooms that nobody is left in without @user.
	emptyCommunitiesSQL = `SELECT c.community_id FROM communities c
		WHERE (c.user_id = @user OR EXISTS (SELECT 1 FROM community_members m WHERE m.community_id = c.community_id AND m.user_id = @user))
			AND NOT EXISTS (SELECT 1 FROM community_members m WHERE m.community_id = c.community_id AND m.user_id <> @user)`
	emptyRoomsSQL = `SELECT mine.room_id FROM chat_room_members mine WHERE mine.user_id = @user
		AND NOT EXISTS (SELECT 1 FROM chat_room_members o WHERE o.room_id = mine.room_id AND o.user_id <> @user)`
	// Posts that go: their own, and everything in a community that goes.
	goingPostsSQL = `SELECT thread_id FROM threads WHERE user_id = @user OR community_id IN (` + emptyCommunitiesSQL + `)`
)

func (r *UserRepository) StoredFiles(ctx context.Context, userID uint) ([]string, error) {
	var names []string
	err := r.writeDB.WithContext(ctx).Raw(`SELECT DISTINCT name FROM (
			SELECT unnest(ARRAY[avatar_object_name, banner_object_name]) AS name FROM user_profiles WHERE user_id = @user
			UNION ALL SELECT object_name FROM thread_media WHERE thread_id IN (`+goingPostsSQL+`)
			UNION ALL SELECT o.object_name FROM thread_poll_options o JOIN thread_polls p ON p.poll_id = o.poll_id WHERE p.thread_id IN (`+goingPostsSQL+`)
			UNION ALL SELECT m.object_name FROM chat_media m JOIN chats c ON c.chat_id = m.chat_id
				WHERE c.sender_id = @user OR c.room_id IN (`+emptyRoomsSQL+`)
			UNION ALL SELECT substring(avatar_url FROM 'group-avatar/.*$') FROM chat_rooms WHERE room_id IN (`+emptyRoomsSQL+`)
			UNION ALL SELECT banner_object_name FROM communities WHERE community_id IN (`+emptyCommunitiesSQL+`)
			UNION ALL SELECT banner_object_name FROM community_events WHERE community_id IN (`+emptyCommunitiesSQL+`)
			UNION ALL SELECT banner_object_name FROM events WHERE user_id = @user
			UNION ALL SELECT doc->>'object_name' FROM events e, jsonb_array_elements(e.docs) doc WHERE e.user_id = @user
			UNION ALL SELECT f.object_name FROM feedback_media f JOIN feedbacks b ON b.id = f.feedback_id WHERE b.user_id = @user
		) files WHERE name <> ''`, sql.Named("user", userID)).Scan(&names).Error
	return names, err
}

// deleteAccountSQL runs in this order. The numbers of others go down first, because the rows that were
// counted go with the account. The database deletes everything that points at it.
var deleteAccountSQL = []string{
	`UPDATE threads t SET like_count = GREATEST(t.like_count - 1, 0) FROM likes l WHERE l.user_id = @user AND l.thread_id = t.thread_id`,
	`UPDATE threads t SET bookmark_count = GREATEST(t.bookmark_count - 1, 0) FROM bookmarks b WHERE b.user_id = @user AND b.thread_id = t.thread_id`,
	`UPDATE threads t SET repost_count = GREATEST(t.repost_count - mine.n, 0)
		FROM (SELECT original_thread_id AS id, count(*) AS n FROM threads WHERE user_id = @user AND type = 'REPOST' GROUP BY 1) mine WHERE mine.id = t.thread_id`,
	`UPDATE threads t SET comment_count = GREATEST(t.comment_count - mine.n, 0)
		FROM (SELECT parent_id AS id, count(*) AS n FROM threads WHERE user_id = @user AND type <> 'REPOST' GROUP BY 1) mine WHERE mine.id = t.thread_id`,
	`UPDATE thread_poll_options o SET vote_count = GREATEST(o.vote_count - 1, 0) FROM thread_poll_votes v WHERE v.user_id = @user AND v.option_id = o.option_id`,
	`UPDATE thread_polls p SET total_votes = GREATEST(p.total_votes - 1, 0) FROM thread_poll_votes v WHERE v.user_id = @user AND v.poll_id = p.poll_id`,
	`UPDATE user_stats s SET follower_count = GREATEST(s.follower_count - 1, 0) FROM user_relationships f WHERE f.follower_id = @user AND f.following_id = s.user_id`,
	`UPDATE user_stats s SET following_count = GREATEST(s.following_count - 1, 0) FROM user_relationships f WHERE f.following_id = @user AND f.follower_id = s.user_id`,
	`UPDATE events e SET participant_count = GREATEST(e.participant_count - 1, 0) FROM event_participants p WHERE p.user_id = @user AND p.event_id = e.id`,
	`UPDATE chat_rooms r SET member_count = GREATEST(r.member_count - 1, 0) FROM chat_room_members m WHERE m.user_id = @user AND m.room_id = r.room_id`,
	`UPDATE communities c SET member_count = GREATEST(c.member_count - 1, 0) FROM community_members m WHERE m.user_id = @user AND m.community_id = c.community_id`,
	`UPDATE community_events e SET comment_count = GREATEST(e.comment_count - mine.n, 0)
		FROM (SELECT community_event_id AS id, count(*) AS n FROM community_event_comments WHERE user_id = @user GROUP BY 1) mine WHERE mine.id = e.id`,
	`UPDATE community_events e SET pinned_comment_id = NULL FROM community_event_comments c WHERE c.user_id = @user AND c.id = e.pinned_comment_id`,

	`DELETE FROM threads WHERE type = 'REPOST' AND original_thread_id IN (` + goingPostsSQL + `)`,
	`DELETE FROM communities WHERE community_id IN (` + emptyCommunitiesSQL + `)`,
	`DELETE FROM chat_rooms WHERE room_id IN (` + emptyRoomsSQL + `)`,

	// The communities that stay belong to another admin now, and so do the events in them.
	`UPDATE communities c SET user_id = (SELECT m.user_id FROM community_members m WHERE m.community_id = c.community_id AND m.user_id <> @user
		ORDER BY m.role, m.admin_since, m.joined_at, m.user_id LIMIT 1) WHERE c.user_id = @user`,
	`UPDATE community_events e SET created_by_user_id = c.user_id FROM communities c WHERE e.created_by_user_id = @user AND c.community_id = e.community_id`,

	`DELETE FROM verification_codes WHERE email = (SELECT email FROM users WHERE user_id = @user)`,
	`DELETE FROM community_action_confirmations WHERE actor_user_id = @user OR target_user_id = @user`,
	`DELETE FROM event_action_confirmations WHERE actor_user_id = @user`,
	`DELETE FROM users WHERE user_id = @user`,
}

// Cached posts and communities show the old numbers until they expire, five minutes later at most.
func (r *UserRepository) DeleteAccount(ctx context.Context, userID uint) error {
	return r.writeDB.WithContext(ctx).Transaction(func(tx *gorm.DB) error {
		if err := tx.Exec("SET LOCAL statement_timeout = '5min'").Error; err != nil {
			return err
		}
		var due []uint
		if err := tx.Raw("SELECT user_id FROM users WHERE user_id = ? AND delete_after <= now() FOR UPDATE", userID).Scan(&due).Error; err != nil || len(due) == 0 {
			return err
		}
		// Again, because people may have joined or left in the meantime.
		if err := giveCommunitiesAnAdmin(tx, userID); err != nil {
			return err
		}
		for _, query := range deleteAccountSQL {
			if err := tx.Exec(query, sql.Named("user", userID)).Error; err != nil {
				return err
			}
		}
		return nil
	})
}
