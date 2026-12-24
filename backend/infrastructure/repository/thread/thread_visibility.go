package threadrepo

import (
	"database/sql"
	"errors"
	"strings"

	"gorm.io/gorm"

	threadmodel "github.com/sunibgram/domain/model/thread"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

// authorVisibleSQL decides whether viewer @v may see what the person in alias T did: private
// account, block, mute, account about to be deleted.
var authorVisibleSQL = `(T.user_id = @v OR (
		(NOT EXISTS (SELECT 1 FROM user_settings s WHERE s.user_id = T.user_id AND s.is_private)
			OR EXISTS (SELECT 1 FROM user_relationships f WHERE f.follower_id = @v AND f.following_id = T.user_id))
		AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = @v AND b.blocked_id = T.user_id)
		AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = T.user_id AND b.blocked_id = @v)
		AND NOT EXISTS (SELECT 1 FROM notification_user_mutes m WHERE m.user_id = @v AND m.muted_user_id = T.user_id)
		AND ` + infrarepoShared.NotLeaving("T.user_id") + `))`

// notArchivedSQL also hides the replies: a conversation leaves and comes back as a whole. The author
// reads an archived post only through ListFilter.Archived.
const notArchivedSQL = `(T.archived_at IS NULL OR T.archived_at > now())
	AND (T.root_id IS NULL OR NOT EXISTS (SELECT 1 FROM threads first WHERE first.thread_id = T.root_id AND first.archived_at <= now()))`

// notBannedSQL hides a community from someone it banned, except what they posted there themselves.
const notBannedSQL = `(T.user_id = @v OR NOT EXISTS (
	SELECT 1 FROM community_bans ban WHERE ban.community_id = T.community_id AND ban.user_id = @v))`

// postVisibleSQL adds the community the post in alias T belongs to.
var postVisibleSQL = `(
	` + authorVisibleSQL + `
	AND ` + notArchivedSQL + `
	AND (T.community_id IS NULL
		OR (EXISTS (SELECT 1 FROM communities c WHERE c.community_id = T.community_id AND c.visibility = 'PUBLIC') AND ` + notBannedSQL + `)
		OR EXISTS (SELECT 1 FROM community_members cm WHERE cm.community_id = T.community_id AND cm.user_id = @v)))`

// A repost is visible only when the post behind it is visible too.
var threadVisibleSQL = strings.ReplaceAll(postVisibleSQL, "T.", "threads.") + `
	AND (threads.type <> 'REPOST' OR EXISTS (
		SELECT 1 FROM threads src WHERE src.thread_id = threads.original_thread_id
		AND ` + strings.ReplaceAll(postVisibleSQL, "T.", "src.") + `))`

// ApplyThreadVisibility keeps only posts the viewer may see. Every list of posts must use it.
// A nil viewer is a guest: public accounts and public communities only.
func ApplyThreadVisibility(db *gorm.DB, viewerID *uint) *gorm.DB {
	var viewer uint
	if viewerID != nil {
		viewer = *viewerID
	}
	return db.Where("("+threadVisibleSQL+")", sql.Named("v", viewer))
}

// CanSee reports whether the viewer may open one post.
func (r *threadCached) CanSee(viewerID, threadID uint) (bool, error) {
	ids, err := r.VisibleIDs(viewerID, []uint{threadID})
	return len(ids) > 0, err
}

func (r *threadCached) VisibleIDs(viewerID uint, threadIDs []uint) ([]uint, error) {
	var ids []uint
	err := ApplyThreadVisibility(r.db.readDB.Table("threads"), &viewerID).
		Where("threads.thread_id IN ?", threadIDs).Pluck("threads.thread_id", &ids).Error
	return ids, err
}

// FindVisible loads the post a viewer acts on (like, save, repost, share, vote). A repost
// resolves to the post behind it. A post the viewer may not see is reported as not found.
func (r *threadCached) FindVisible(viewerID, threadID uint) (*threadmodel.Thread, error) {
	thread, err := r.FindByID(threadID)
	if err == nil && thread.Type == threadmodel.ThreadTypeRepost && thread.OriginalThreadID != nil {
		thread, err = r.FindByID(*thread.OriginalThreadID)
	}
	if errors.Is(err, gorm.ErrRecordNotFound) {
		return nil, errors.New("thread not found")
	}
	if err != nil {
		return nil, err
	}
	visible, err := r.CanSee(viewerID, thread.ThreadID)
	if err != nil {
		return nil, err
	}
	if !visible {
		return nil, errors.New("thread not found")
	}
	return thread, nil
}

func (r *threadCached) WhyHidden(viewerID, threadID uint) (*threadmodel.HiddenError, error) {
	var why threadmodel.HiddenError
	err := r.db.readDB.Raw(`
		SELECT t.user_id, u.user_name AS username, c.community_id, c.name AS community_name, CASE
			WHEN t.user_id = @v THEN 'ended'
			WHEN EXISTS (SELECT 1 FROM user_settings s WHERE s.user_id = t.user_id AND s.is_private)
				AND NOT EXISTS (SELECT 1 FROM user_relationships f WHERE f.follower_id = @v AND f.following_id = t.user_id)
				THEN 'private'
			WHEN EXISTS (SELECT 1 FROM community_bans ban WHERE ban.community_id = c.community_id AND ban.user_id = @v) THEN 'banned'
			WHEN c.visibility <> 'PUBLIC'
				AND NOT EXISTS (SELECT 1 FROM community_members m WHERE m.community_id = c.community_id AND m.user_id = @v)
				THEN 'members'
			WHEN t.archived_at <= now() THEN CASE t.archive_rule WHEN 'day' THEN 'ended' ELSE '' END
			WHEN EXISTS (SELECT 1 FROM notification_user_mutes m WHERE m.user_id = @v AND m.muted_user_id = t.user_id)
				THEN 'muted'
			ELSE '' END AS reason
		FROM threads opened
		JOIN threads t ON t.thread_id = CASE WHEN opened.type = 'REPOST' THEN opened.original_thread_id ELSE opened.thread_id END
		JOIN users u ON u.user_id = t.user_id
		LEFT JOIN communities c ON c.community_id = t.community_id
		WHERE opened.thread_id = @id AND (t.user_id <> @v OR t.archived_at <= now() AND t.archive_rule = 'day') AND NOT EXISTS (
			SELECT 1 FROM user_blocks b
			WHERE (b.blocker_id = @v AND b.blocked_id = t.user_id) OR (b.blocker_id = t.user_id AND b.blocked_id = @v)) AND `+infrarepoShared.NotLeaving("t.user_id"),
		sql.Named("v", viewerID), sql.Named("id", threadID)).Scan(&why).Error
	if err != nil || why.Reason == "" {
		return nil, err
	}
	return &why, nil
}
