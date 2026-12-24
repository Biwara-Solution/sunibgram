package threadrepo

import (
	"context"
	"crypto/rand"
	"database/sql"
	"encoding/hex"
	"errors"
	"fmt"
	"log"
	"strconv"
	"strings"
	"time"

	threadmodel "github.com/sunibgram/domain/model/thread"
)

const (
	forYouVisitTTL = 30 * time.Minute
	// Ranking is the heaviest thing the database does. When a thousand people open the app at once, the
	// ones who would wait longer than this see the newest posts first for that visit.
	forYouAtOnce   = 8
	forYouWait     = time.Second
	newCountTTL    = 15 * time.Second
	newCountMax    = 100
	sharedPostsTTL = 15 * time.Second
)

// topicsSQL lists the topics of the post in alias T: its community and its hashtags.
const topicsSQL = `(SELECT 'c' || T.community_id AS key WHERE T.community_id IS NOT NULL
	UNION ALL SELECT 'h' || h.hashtag_id FROM thread_hashtags h WHERE h.thread_id = T.thread_id)`

const notHiddenSQL = `NOT EXISTS (SELECT 1 FROM post_hidden h WHERE h.user_id = @v AND h.thread_id IN (threads.thread_id, threads.original_thread_id))`

// wantedSQL drops posts marked Not interested and posts already seen three times.
var wantedSQL = fmt.Sprintf(`(`+notHiddenSQL+`
	AND NOT EXISTS (SELECT 1 FROM post_seen s WHERE s.user_id = @v AND s.times >= %d
		AND s.thread_id = CASE WHEN threads.type = 'REPOST' THEN threads.original_thread_id ELSE threads.thread_id END))`, forYouMaxSeen)

// historySQL reads what the student did in the last 12 weeks.
var historySQL = func() string {
	topics := strings.ReplaceAll(topicsSQL, "T.", "t.")
	return fmt.Sprintf(`WITH acted AS (
		(SELECT thread_id, %d AS person, 0 AS reply, 1.0 AS topic, created_at AS at FROM likes
			WHERE user_id = @v AND created_at > @history ORDER BY created_at DESC LIMIT 1000)
		UNION ALL (SELECT thread_id, 0, 0, 1.0, created_at FROM bookmarks
			WHERE user_id = @v AND created_at > @history ORDER BY created_at DESC LIMIT 1000)
		UNION ALL (SELECT parent_id, %d, 1, 1.0, created_at FROM threads
			WHERE user_id = @v AND created_at > @history AND parent_id IS NOT NULL ORDER BY created_at DESC LIMIT 1000)
		UNION ALL (SELECT original_thread_id, %d, 0, 0.0, created_at FROM threads
			WHERE user_id = @v AND created_at > @history AND type = 'REPOST' ORDER BY created_at DESC LIMIT 1000)
		UNION ALL (SELECT thread_id, 0, 0, CASE WHEN seconds = 0 THEN %g ELSE %g END, seen_at FROM post_seen
			WHERE user_id = @v AND seen_at > now() - interval '7 days' AND times > 0 AND (seconds = 0 OR seconds >= %d))
	), weighed AS (
		SELECT t.thread_id, t.user_id, t.community_id, a.person * a.age AS person, a.reply, a.topic * a.age AS topic
		FROM (SELECT *, CASE WHEN at > now() - interval '15 minutes' THEN %g WHEN at > now() - interval '1 hour' THEN %g
			WHEN at > now() - interval '7 days' THEN %g WHEN at > now() - interval '30 days' THEN %g ELSE 1 END AS age FROM acted) a
		JOIN threads t ON t.thread_id = a.thread_id
	)
	SELECT 'p' || user_id AS key, sum(person) AS points, sum(reply) AS replies FROM weighed WHERE person > 0 GROUP BY user_id
	UNION ALL SELECT topic.key, sum(t.topic), 0 FROM weighed t CROSS JOIN LATERAL %s topic WHERE t.topic <> 0 GROUP BY topic.key
	UNION ALL SELECT 'x' || marked.key, count(*), 0 FROM post_hidden JOIN threads t ON t.thread_id = post_hidden.thread_id
		CROSS JOIN LATERAL (SELECT 'p' || t.user_id AS key UNION ALL SELECT key FROM %s topic) marked
		WHERE post_hidden.user_id = @v AND post_hidden.created_at > @history GROUP BY marked.key`,
		pointsLike, pointsReply, pointsShare, pointsPass, pointsStay, staySeconds, last15Min, lastHour, lastWeek, lastMonth, topics, topics)
}()

// forYouPoolSQL gathers the posts to rank. Every source is small and newest or best first, so the
// cost does not grow with the number of posts in the database.
var forYouPoolSQL = func() string {
	// Who may see a post is checked once, after gathering. Five copies of those rules cost the
	// database more time to plan than to run.
	always := ` AND threads.created_at > @since AND (threads.archived_at IS NULL OR threads.archived_at > now()) AND ` + wantedSQL
	source := func(popular bool, from, where, order string, limit int) string {
		return fmt.Sprintf(`(SELECT threads.thread_id, %t AS popular FROM %s WHERE %s%s ORDER BY %s LIMIT %d)`, popular, from, where, always, order, limit)
	}
	// Reads the newest posts of each person or community through the index, so posts by everyone
	// else are never looked at.
	each := func(owners, column string, limit int) string {
		return fmt.Sprintf(`(%s) owner(id) CROSS JOIN LATERAL (SELECT * FROM threads t WHERE t.%s = owner.id AND t.created_at > @since ORDER BY t.created_at DESC, t.thread_id DESC LIMIT %d) threads`, owners, column, limit)
	}
	const (
		newest   = `threads.created_at DESC, threads.thread_id DESC`
		answered = `(threads.parent_id IS NULL OR threads.like_count + threads.repost_count + threads.comment_count > 0)`
		stranger = `threads.user_id <> @v AND threads.type <> 'REPOST' AND `
	)
	return `WITH follows AS MATERIALIZED (
			SELECT following_id AS id FROM user_relationships WHERE follower_id = @v ORDER BY created_at DESC LIMIT 1000
		), liked AS MATERIALIZED (
			SELECT recent.thread_id, count(*) AS people FROM (SELECT id FROM follows LIMIT 500) f
			CROSS JOIN LATERAL (SELECT thread_id FROM likes WHERE user_id = f.id AND created_at > now() - interval '3 days'
				ORDER BY created_at DESC LIMIT 20) recent
			GROUP BY recent.thread_id ORDER BY people DESC, recent.thread_id DESC LIMIT 1000
		), pool AS (` + strings.Join([]string{
		source(false, `threads`, `threads.user_id = @v AND threads.parent_id IS NULL AND threads.type <> 'REPOST' AND threads.created_at > @own`, newest, 5),
		source(false, each(`SELECT id FROM follows`, "user_id", 20), answered, newest, 300),
		source(false, each(`SELECT community_id FROM community_members WHERE user_id = @v`, "community_id", 100), stranger+answered, newest, 200),
		source(false, `(SELECT * FROM liked LIMIT 300) liked JOIN threads ON threads.thread_id = liked.thread_id`, stranger+answered, `liked.people DESC, `+newest, 100),
		`(SELECT threads.thread_id, shared.popular FROM (
			SELECT unnest(CAST(string_to_array(@popular, ',') AS bigint[])) AS id, true AS popular
			UNION ALL SELECT unnest(CAST(string_to_array(@others, ',') AS bigint[])), false) shared
			JOIN threads ON threads.thread_id = shared.id WHERE threads.user_id <> @v` + always + `)`,
	}, " UNION ALL ") + `)
		SELECT t.thread_id, t.user_id, t.community_id, t.created_at, t.popular,
			CASE WHEN t.type = 'REPOST' THEN t.original_thread_id END AS repost_of,
			p.like_count AS likes, p.comment_count AS replies, p.repost_count + p.share_count AS shares, p.bookmark_count AS saves,
			p.view_count AS views, (SELECT count(*) FROM reports WHERE reported_post_id = p.thread_id) AS reports,
			COALESCE(liked.people, 0) AS liked_by_followed, COALESCE(seen.times, 0) AS seen,
			EXISTS (SELECT 1 FROM user_relationships f WHERE f.follower_id = @v AND f.following_id = t.user_id) AS followed,
			COALESCE((SELECT a.faculty_id = @faculty FROM user_faculties a WHERE a.user_id = t.user_id), false) AS same_faculty,
			COALESCE((SELECT a.faculty_location_id = @campus FROM user_profiles a WHERE a.user_id = t.user_id), false) AS same_campus,
			EXISTS (SELECT 1 FROM community_members cm WHERE cm.community_id = t.community_id AND cm.user_id = @v) AS in_my_community,
			COALESCE((SELECT string_agg(key, ' ') FROM ` + strings.ReplaceAll(topicsSQL, "T.", "p.") + ` topic), '') AS topics
		FROM (SELECT threads.thread_id, threads.user_id, threads.community_id, threads.created_at, threads.type, threads.original_thread_id, found.popular FROM threads
			JOIN (SELECT thread_id, bool_or(popular) AS popular FROM pool GROUP BY thread_id) found ON found.thread_id = threads.thread_id
			WHERE ` + threadVisibleSQL + ` AND ` + parentVisibleSQL + `) t
		JOIN threads p ON p.thread_id = CASE WHEN t.type = 'REPOST' THEN t.original_thread_id ELSE t.thread_id END
		LEFT JOIN liked ON liked.thread_id = p.thread_id
		LEFT JOIN post_seen seen ON seen.user_id = @v AND seen.thread_id = p.thread_id`
}()

// sharedPostsSQL has the sources that are the same for many students: popular posts, the newest ones,
// and the newest of a faculty. When everybody opens the app at once they are read once, not a
// thousand times. A little more than needed, because each student has seen some of them.
var sharedPostsSQL = func() map[string]string {
	ids := func(extra, order string, limit int) string {
		return fmt.Sprintf(`SELECT threads.thread_id FROM threads WHERE threads.type <> 'REPOST'
			AND (threads.parent_id IS NULL OR threads.like_count + threads.repost_count + threads.comment_count > 0)
			AND (threads.archived_at IS NULL OR threads.archived_at > now()) AND %s
			ORDER BY %s threads.created_at DESC, threads.thread_id DESC LIMIT %d`, extra, order, limit)
	}
	return map[string]string{
		"popular": ids(`threads.created_at > @since AND threads.feed_score > 0`, `threads.feed_score DESC,`, 240),
		"new":     ids(`threads.created_at > @since`, ``, 120),
		"faculty": ids(`threads.created_at > now() - interval '2 days' AND EXISTS (
			SELECT 1 FROM user_faculties m WHERE m.user_id = threads.user_id AND m.faculty_id = @faculty OFFSET 0)`, ``, 120), // OFFSET 0: check each new post, do not list the whole faculty
	}
}()

func (r *threadCached) sharedPosts(ctx context.Context, source string, faculty uint, since time.Time) (string, error) {
	key := fmt.Sprintf("feed:shared:%s:%d", source, faculty)
	var list string
	if err := r.cache.Get(ctx, key, &list); err == nil {
		return list, nil
	}
	v, err, _ := r.build.Do(key, func() (any, error) {
		// Shared by every request that waits, so it must not stop when the first one leaves.
		ctx := context.WithoutCancel(ctx)
		var ids []string
		if err := r.db.readDB.WithContext(ctx).Raw(sharedPostsSQL[source], sql.Named("since", since), sql.Named("faculty", faculty)).Scan(&ids).Error; err != nil {
			return "", err
		}
		list := strings.Join(ids, ",")
		if len(ids) >= topListCacheFrom {
			_ = r.cache.Set(ctx, key, list, sharedPostsTTL)
		}
		return list, nil
	})
	if err != nil {
		return "", err
	}
	return v.(string), nil
}

// gather reads the posts to rank for one student.
func (r *threadCached) gather(ctx context.Context, viewerID uint, now time.Time) ([]candidate, error) {
	db := r.db.readDB.WithContext(ctx)
	var me struct{ Faculty, Campus uint }
	if err := db.Raw(`SELECT COALESCE((SELECT faculty_id FROM user_faculties WHERE user_id = @v LIMIT 1), 0) AS faculty,
		COALESCE((SELECT faculty_location_id FROM user_profiles WHERE user_id = @v LIMIT 1), 0) AS campus`, sql.Named("v", viewerID)).Scan(&me).Error; err != nil {
		return nil, err
	}
	since := now.Add(-forYouMaxAge)
	lists := map[string]string{}
	for _, source := range []string{"popular", "new", "faculty"} {
		var of uint
		if source == "faculty" {
			if of = me.Faculty; of == 0 {
				continue
			}
		}
		list, err := r.sharedPosts(ctx, source, of, since)
		if err != nil {
			return nil, err
		}
		lists[source] = list
	}
	var pool []candidate
	err := db.Raw(forYouPoolSQL, sql.Named("v", viewerID), sql.Named("since", since), sql.Named("own", now.Add(-forYouOwnFirst)),
		sql.Named("faculty", me.Faculty), sql.Named("campus", me.Campus),
		sql.Named("popular", lists["popular"]), sql.Named("others", strings.Trim(lists["new"]+","+lists["faculty"], ","))).Scan(&pool).Error
	return pool, err
}

// ForYou returns one page of the ranked feed. The first page ranks a new list and keeps it for
// the visit, so the order stays the same while the student scrolls. After the last ranked post
// the feed goes on with everything else, newest first, and ends with the posts this student has
// already seen three times. Without those, someone who reads everything would get an empty feed.
//
// Cursors: "r.<visit>.<place>" inside the ranked list, "o.<visit>.<recent cursor>" in the older
// posts and "s.<visit>.<recent cursor>" in the seen ones.
func (r *threadCached) ForYou(ctx context.Context, viewerID uint, cursor string, limit int) (*threadmodel.Page, error) {
	part, visit, place := "r", "", "0"
	if cursor == "" {
		raw := make([]byte, 6)
		_, _ = rand.Read(raw)
		visit = hex.EncodeToString(raw)
	} else {
		fields := strings.Split(cursor, ".")
		if len(fields) != 3 || (fields[0] != "r" && fields[0] != "o" && fields[0] != "s") || len(fields[1]) != 12 {
			return nil, errInvalidCursor
		}
		part, visit, place = fields[0], fields[1], fields[2]
	}
	ranked := r.forYouVisit(ctx, viewerID, visit)
	ids := make([]uint, len(ranked))
	reasons := make(map[uint]threadmodel.FeedReason, len(ranked))
	for i, post := range ranked {
		ids[i] = post.ID
		reasons[post.ID] = post.Reason
	}

	page := &threadmodel.Page{}
	if part == "r" {
		offset, err := strconv.Atoi(place)
		if err != nil || offset < 0 {
			return nil, errInvalidCursor
		}
		var next int
		if page, next, err = r.pageOfIDs(ctx, viewerID, ids, offset, limit); err != nil {
			return nil, err
		}
		for _, t := range page.Threads {
			page.Reasons = append(page.Reasons, reasons[t.ThreadID])
		}
		if next < len(ids) {
			page.NextCursor = fmt.Sprintf("r.%s.%d", visit, next)
			return page, nil
		}
		if len(page.Threads) == limit {
			page.NextCursor = "o." + visit + "."
			return page, nil
		}
		part, place = "o", ""
	}

	for {
		filter := threadmodel.ListFilter{Types: []threadmodel.ThreadType{threadmodel.ThreadTypePost}, Wanted: part == "o", SeenOften: part == "s"}
		rest, err := r.list(ctx, viewerID, filter, ids, place, limit-len(page.Threads))
		if err != nil {
			return nil, err
		}
		page.Threads = append(page.Threads, rest.Threads...)
		page.Parents = append(page.Parents, rest.Parents...)
		if rest.NextCursor != "" {
			page.NextCursor = part + "." + visit + "." + rest.NextCursor
			return page, nil
		}
		if part == "s" {
			return page, nil
		}
		part, place = "s", ""
		if len(page.Threads) == limit {
			page.NextCursor = "s." + visit + "."
			return page, nil
		}
	}
}

// forYouVisit returns the ranked posts of a visit. When they are gone (Redis down, or a tab left
// open for long) it ranks again: the app already skips posts it has on screen. When ranking fails
// or too many others are waiting, the list is empty and the whole visit is newest first.
func (r *threadCached) forYouVisit(ctx context.Context, viewerID uint, visit string) []rankedPost {
	key := fmt.Sprintf("feed:foryou:%d:%s", viewerID, visit)
	var ranked []rankedPost
	if err := r.cache.Get(ctx, key, &ranked); err == nil {
		return ranked
	}
	ranked, err := r.rank(ctx, viewerID)
	if err != nil {
		log.Printf("for you: posts not ranked: %v", err)
		ranked = []rankedPost{}
	}
	_ = r.cache.Set(ctx, key, ranked, forYouVisitTTL)
	return ranked
}

func (r *threadCached) rank(ctx context.Context, viewerID uint) ([]rankedPost, error) {
	select {
	case r.ranking <- struct{}{}:
		defer func() { <-r.ranking }()
	case <-time.After(forYouWait):
		return nil, errors.New("too many at once")
	}
	now := time.Now()
	pool, err := r.gather(ctx, viewerID, now)
	if err != nil {
		return nil, err
	}
	var rows []struct {
		Key             string
		Points, Replies float64
	}
	if err := r.db.readDB.WithContext(ctx).Raw(historySQL, sql.Named("v", viewerID), sql.Named("history", now.Add(-historyMaxAge))).Scan(&rows).Error; err != nil {
		log.Printf("for you: ranked without history: %v", err)
	}
	done := make(history, len(rows))
	for _, row := range rows {
		done[row.Key] = struct{ Points, Replies float64 }{row.Points, row.Replies}
	}
	return rankForYou(viewerID, pool, done, now), nil
}

// LastID is the newest post id. The app sends it back to ask how many posts came after it.
func (r *threadCached) LastID(ctx context.Context) (uint, error) {
	var id uint
	err := r.db.readDB.WithContext(ctx).Raw("SELECT COALESCE(MAX(thread_id), 0) FROM threads").Scan(&id).Error
	return id, err
}

// CountNew counts posts by others that came after sinceID and that the viewer may see, up to 100.
func (r *threadCached) CountNew(ctx context.Context, viewerID, sinceID uint) (int64, error) {
	key := fmt.Sprintf("feed:new:%d:%d", viewerID, sinceID)
	var count int64
	if err := r.cache.Get(ctx, key, &count); err == nil {
		return count, nil
	}
	newer := ApplyThreadVisibility(r.db.readDB.WithContext(ctx).Table("threads"), &viewerID).Select("1").
		Where("threads.thread_id > ? AND threads.type = 'POST' AND threads.user_id <> ?", sinceID, viewerID).Limit(newCountMax)
	if err := r.db.readDB.WithContext(ctx).Table("(?) AS newer", newer).Count(&count).Error; err != nil {
		return 0, err
	}
	_ = r.cache.Set(ctx, key, count, newCountTTL)
	return count, nil
}
