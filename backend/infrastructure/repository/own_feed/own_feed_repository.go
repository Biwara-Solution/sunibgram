package ownfeedrepo

import (
	"encoding/json"
	"errors"

	"gorm.io/gorm"

	ownfeedmodel "github.com/sunibgram/domain/model/own_feed"
	ownfeedrepoiface "github.com/sunibgram/domain/repository/own_feed"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

type ownFeedRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
}

func NewOwnFeedRepository(writeDB, readDB *gorm.DB) ownfeedrepoiface.IOwnFeedRepository {
	return &ownFeedRepository{writeDB: writeDB, readDB: readDB}
}

func (r *ownFeedRepository) Save(feed *ownfeedmodel.Feed) error {
	err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		if feed.FeedID == 0 {
			if err := tx.Create(feed).Error; err != nil {
				return err
			}
		} else {
			if err := tx.Select("name", "topics", "is_public").Updates(feed).Error; err != nil {
				return err
			}
			if err := tx.Exec("DELETE FROM feed_people WHERE feed_id = ?", feed.FeedID).Error; err != nil {
				return err
			}
		}
		if len(feed.PeopleIDs) == 0 {
			return nil
		}
		return tx.Exec(`INSERT INTO feed_people (feed_id, user_id)
			SELECT @feed, u.user_id FROM users u WHERE u.user_id IN @people AND `+notBlocked("u.user_id"),
			map[string]any{"feed": feed.FeedID, "people": feed.PeopleIDs, "v": feed.UserID}).Error
	})
	if err = infrarepoShared.NameError(err); err != nil && err.Error() == "name is already used" {
		return errors.New("feed name already exists")
	}
	return err
}

func (r *ownFeedRepository) Delete(feedID uint) error {
	return r.writeDB.Delete(&ownfeedmodel.Feed{}, feedID).Error
}

// notBlocked needs @v. Neither of the two blocked the other, and the person is not leaving.
func notBlocked(person string) string {
	return `NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = @v AND b.blocked_id = ` + person + `
		OR b.blocker_id = ` + person + ` AND b.blocked_id = @v) AND ` + infrarepoShared.NotLeaving(person)
}

// open selects the feeds that the viewer may open.
func (r *ownFeedRepository) open(viewerID uint) *gorm.DB {
	return r.readDB.Model(&ownfeedmodel.Feed{}).
		Select(`feeds.*, (SELECT u.user_name FROM users u WHERE u.user_id = feeds.user_id) AS owner_name,
			EXISTS (SELECT 1 FROM feed_followers f WHERE f.feed_id = feeds.feed_id AND f.user_id = ?) AS added`, viewerID).
		Where("(feeds.user_id = @v OR feeds.is_public AND "+notBlocked("feeds.user_id")+")", map[string]any{"v": viewerID})
}

func (r *ownFeedRepository) Find(viewerID, feedID uint) (*ownfeedmodel.Feed, error) {
	var feed ownfeedmodel.Feed
	err := r.open(viewerID).Where("feeds.feed_id = ?", feedID).Take(&feed).Error
	if errors.Is(err, gorm.ErrRecordNotFound) {
		return nil, errors.New("feed not found")
	}
	if err != nil {
		return nil, err
	}
	err = r.readDB.Table("feed_people").Where("feed_id = ?", feedID).Order("user_id").Pluck("user_id", &feed.PeopleIDs).Error
	return &feed, err
}

func (r *ownFeedRepository) List(viewerID uint) ([]ownfeedmodel.Feed, error) {
	var feeds []ownfeedmodel.Feed
	err := r.open(viewerID).
		Where("(feeds.user_id = ? OR feeds.feed_id IN (SELECT feed_id FROM feed_followers WHERE user_id = ?))", viewerID, viewerID).
		Order("feeds.feed_id").Find(&feeds).Error
	return feeds, err
}

func (r *ownFeedRepository) Add(viewerID, feedID uint) error {
	return r.writeDB.Exec("INSERT INTO feed_followers (user_id, feed_id) VALUES (?, ?) ON CONFLICT DO NOTHING", viewerID, feedID).Error
}

func (r *ownFeedRepository) Remove(viewerID, feedID uint) error {
	return r.writeDB.Exec("DELETE FROM feed_followers WHERE user_id = ? AND feed_id = ?", viewerID, feedID).Error
}

func (r *ownFeedRepository) Order(userID uint) ([]string, error) {
	var raw string
	if err := r.readDB.Raw("SELECT feed_order::text FROM user_settings WHERE user_id = ?", userID).Scan(&raw).Error; err != nil {
		return nil, err
	}
	order := []string{}
	if raw == "" {
		return order, nil
	}
	return order, json.Unmarshal([]byte(raw), &order)
}

func (r *ownFeedRepository) SetOrder(userID uint, order []string) error {
	raw, err := json.Marshal(order)
	if err != nil {
		return err
	}
	return r.writeDB.Exec("UPDATE user_settings SET feed_order = CAST(? AS jsonb) WHERE user_id = ?", string(raw), userID).Error
}
