package hashtagrepo

import (
	"context"
	"time"

	"github.com/google/uuid"
	"golang.org/x/sync/singleflight"
	"gorm.io/gorm"
	"gorm.io/gorm/clause"

	hashtagmodel "github.com/sunibgram/domain/model/hashtag"
	hashtagrepoiface "github.com/sunibgram/domain/repository/hashtag"
	"github.com/sunibgram/infrastructure/cache"
)

const (
	topicsKey = "topics"
	topicsTTL = 5 * time.Minute
	topicsMax = 5
	// With fewer topics than this in a day, the list covers a week.
	topicsMin = 3
)

type hashtagRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
	cache   *cache.Cache
	build   singleflight.Group
}

func NewHashtagRepository(writeDB, readDB *gorm.DB, c *cache.Cache) hashtagrepoiface.IHashtagRepository {
	return &hashtagRepository{writeDB: writeDB, readDB: readDB, cache: c}
}

func (r *hashtagRepository) UpsertHashtags(ctx context.Context, names []string) (map[string]uuid.UUID, error) {
	ids := make(map[string]uuid.UUID, len(names))
	if len(names) == 0 {
		return ids, nil
	}

	hashtags := make([]hashtagmodel.Hashtag, len(names))
	for i, name := range names {
		hashtags[i] = hashtagmodel.Hashtag{Name: name}
	}
	if err := r.writeDB.WithContext(ctx).
		Clauses(
			clause.OnConflict{
				Columns:   []clause.Column{{Name: "name"}},
				DoUpdates: clause.Assignments(map[string]any{"name": gorm.Expr("EXCLUDED.name")}),
			},
			clause.Returning{Columns: []clause.Column{{Name: "id"}, {Name: "name"}}},
		).
		Create(&hashtags).Error; err != nil {
		return nil, err
	}

	for _, row := range hashtags {
		ids[row.Name] = row.ID
	}
	return ids, nil
}

func (r *hashtagRepository) SetForThread(ctx context.Context, threadID uint, hashtagIDs []uuid.UUID) error {
	return r.writeDB.WithContext(ctx).Transaction(func(tx *gorm.DB) error {
		old := tx.Where("thread_id = ?", threadID)
		if len(hashtagIDs) > 0 {
			old = old.Where("hashtag_id NOT IN ?", hashtagIDs)
		}
		if err := old.Delete(&hashtagmodel.ThreadHashtag{}).Error; err != nil || len(hashtagIDs) == 0 {
			return err
		}
		links := make([]hashtagmodel.ThreadHashtag, len(hashtagIDs))
		for i, id := range hashtagIDs {
			links[i] = hashtagmodel.ThreadHashtag{ThreadID: threadID, HashtagID: id}
		}
		return tx.Clauses(clause.OnConflict{DoNothing: true}).Omit(clause.Associations).Create(&links).Error
	})
}

// Everyone gets the same list, so only posts that everyone may see count.
const topicsSQL = `WITH posts AS (
	SELECT th.hashtag_id, t.user_id,
		(SELECT f.faculty_name FROM user_faculties uf JOIN faculties f ON f.faculty_id = uf.faculty_id
			WHERE uf.user_id = t.user_id ORDER BY f.faculty_id LIMIT 1) AS faculty
	FROM threads t JOIN thread_hashtags th ON th.thread_id = t.thread_id
	WHERE t.created_at > now() - make_interval(days => @days)
		AND (t.community_id IS NULL OR EXISTS (SELECT 1 FROM communities c WHERE c.community_id = t.community_id AND c.visibility = 'PUBLIC'))
		AND NOT EXISTS (SELECT 1 FROM user_settings s WHERE s.user_id = t.user_id AND s.is_private)
		AND NOT EXISTS (SELECT 1 FROM threads first WHERE first.thread_id = COALESCE(t.root_id, t.thread_id) AND first.archived_at <= now())
), topics AS (
	SELECT hashtag_id, count(*) AS posts FROM posts GROUP BY hashtag_id
	HAVING count(DISTINCT user_id) > 1 ORDER BY posts DESC, hashtag_id LIMIT @max
)
SELECT h.name, topics.posts,
	COALESCE((SELECT p.faculty FROM posts p WHERE p.hashtag_id = topics.hashtag_id
		GROUP BY p.faculty HAVING count(*) * 2 > topics.posts), '') AS faculty
FROM topics JOIN hashtags h ON h.id = topics.hashtag_id
ORDER BY topics.posts DESC, h.name`

func (r *hashtagRepository) Topics(ctx context.Context) (*hashtagmodel.Topics, error) {
	var topics hashtagmodel.Topics
	if err := r.cache.Get(ctx, topicsKey, &topics); err == nil {
		return &topics, nil
	}
	v, err, _ := r.build.Do(topicsKey, func() (any, error) {
		// Shared by every request that waits, so it must not stop when the first one leaves.
		ctx := context.WithoutCancel(ctx)
		topics := &hashtagmodel.Topics{}
		for _, days := range []int{1, 7} {
			topics.Days, topics.Items = days, []hashtagmodel.Topic{}
			if err := r.readDB.WithContext(ctx).Raw(topicsSQL, map[string]any{"days": days, "max": topicsMax}).
				Scan(&topics.Items).Error; err != nil {
				return nil, err
			}
			if len(topics.Items) >= topicsMin {
				break
			}
		}
		_ = r.cache.Set(ctx, topicsKey, topics, topicsTTL)
		return topics, nil
	})
	if err != nil {
		return nil, err
	}
	return v.(*hashtagmodel.Topics), nil
}
