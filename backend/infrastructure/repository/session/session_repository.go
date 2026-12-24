package sessionrepo

import (
	"context"
	"log"
	"time"

	"gorm.io/gorm"

	sessionrepoiface "github.com/sunibgram/domain/repository/session"
	"github.com/sunibgram/infrastructure/cache"
)

const (
	copyLife = 5 * time.Minute
	// Then the person logs in again, also when they used the app every day.
	longest = "90 days"
)

type sessionRepository struct {
	db    *gorm.DB
	cache *cache.Cache
}

// NewSessionRepository reads from the database that writes, so a session that just ended is never found.
func NewSessionRepository(writeDB *gorm.DB, c *cache.Cache) sessionrepoiface.ISessionRepository {
	return &sessionRepository{db: writeDB, cache: c}
}

func key(id string) string { return "session:" + id }

func (r *sessionRepository) Open(ctx context.Context, id string, userID uint, lasts time.Duration) error {
	// The lock makes a login wait for an admin who closes the account at the same moment.
	opened := r.db.WithContext(ctx).Exec(`INSERT INTO sessions (id, user_id, valid_until)
		SELECT ?, user_id, ?::timestamptz FROM users WHERE user_id = ? AND closed_at IS NULL FOR SHARE`, id, time.Now().Add(lasts), userID)
	if opened.Error == nil && opened.RowsAffected == 0 {
		return sessionrepoiface.ErrNone
	}
	return opened.Error
}

func (r *sessionRepository) Find(ctx context.Context, id string) (uint, error) {
	var userID uint
	if err := r.cache.Get(ctx, key(id), &userID); err != nil {
		if err := r.db.WithContext(ctx).Raw("SELECT user_id FROM sessions WHERE id = ? AND valid_until > now()", id).Scan(&userID).Error; err != nil {
			return 0, err
		}
		if userID != 0 {
			// Not over what forget wrote: it can have ended while this read it.
			_, _ = r.cache.SetNX(ctx, key(id), userID, copyLife)
		}
	}
	if userID == 0 {
		return 0, sessionrepoiface.ErrNone
	}
	return userID, nil
}

func (r *sessionRepository) Renew(ctx context.Context, id string, lasts time.Duration) (uint, error) {
	var userID uint
	err := r.db.WithContext(ctx).Raw(`UPDATE sessions SET valid_until = LEAST(CAST(? AS timestamptz), created_at + interval '`+longest+`')
		WHERE id = ? AND valid_until > now() RETURNING user_id`, time.Now().Add(lasts), id).Scan(&userID).Error
	if err == nil && userID == 0 {
		err = sessionrepoiface.ErrNone
	}
	return userID, err
}

func (r *sessionRepository) End(ctx context.Context, id string) error {
	if err := r.db.WithContext(ctx).Exec("DELETE FROM sessions WHERE id = ?", id).Error; err != nil {
		return err
	}
	r.forget(ctx, id)
	return nil
}

func (r *sessionRepository) EndAll(ctx context.Context, userID uint, except string) ([]string, error) {
	var ended []string
	if err := r.db.WithContext(ctx).Raw("DELETE FROM sessions WHERE user_id = ? AND id <> ? RETURNING id", userID, except).Scan(&ended).Error; err != nil {
		return nil, err
	}
	r.forget(ctx, ended...)
	return ended, nil
}

// forget writes 0 over the copies. Without Redis a copy can come back with it, for five minutes at most.
func (r *sessionRepository) forget(ctx context.Context, ids ...string) {
	if len(ids) == 0 {
		return
	}
	over := make(map[string]any, len(ids))
	for _, id := range ids {
		over[key(id)] = 0
	}
	if err := r.cache.MSet(context.WithoutCancel(ctx), over, copyLife); err != nil {
		log.Printf("sessions ended, but their copies stay for up to %s: %v", copyLife, err)
	}
}

func (r *sessionRepository) DeleteOld(ctx context.Context) error {
	return r.db.WithContext(ctx).Exec("DELETE FROM sessions WHERE valid_until < now()").Error
}
