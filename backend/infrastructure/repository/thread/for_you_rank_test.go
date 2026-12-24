package threadrepo

import (
	"math"
	"testing"
	"time"

	"github.com/sunibgram/infrastructure/testdb"
)

func rankedIDs(posts []rankedPost) []uint {
	ids := make([]uint, len(posts))
	for i, p := range posts {
		ids[i] = p.ID
	}
	return ids
}

// The eight sample posts, their scores and their order are the ones on the approved design page.
func TestScoresMatchTheApprovedExample(t *testing.T) {
	now := time.Now()
	ago := func(hours int) time.Time { return now.Add(-time.Duration(hours) * time.Hour) }
	h := history{
		"p1": {Points: 31, Replies: 6}, "p2": {Points: 1}, "p3": {Points: 11, Replies: 1}, "p7": {Points: 2}, "p8": {Points: 1},
		"study": {Points: 14}, "humour": {Points: 3}, "design": {Points: 11}, "campus": {Points: 5}, "market": {Points: 1},
	}
	samples := []struct {
		candidate
		score float64
	}{
		{candidate{ThreadID: 1, UserID: 1, Topics: "study", CreatedAt: ago(3), SameFaculty: true, SameCampus: true, Followed: true, LikedByFollowed: 2, Views: 120, Likes: 14, Replies: 9, Shares: 1, Saves: 3}, 8.149332},
		{candidate{ThreadID: 2, UserID: 2, Topics: "humour", CreatedAt: ago(7), SameCampus: true, LikedByFollowed: 1, Views: 2400, Likes: 410, Replies: 22, Shares: 60, Saves: 15, Reports: 3}, 0.872263},
		{candidate{ThreadID: 3, UserID: 3, Topics: "design", CreatedAt: ago(5), SameCampus: true, LikedByFollowed: 1, Views: 210, Likes: 26, Replies: 7, Shares: 6, Saves: 19}, 3.922786},
		{candidate{ThreadID: 4, UserID: 4, Topics: "campus", CreatedAt: ago(1), SameFaculty: true, SameCampus: true, Views: 12, Likes: 1, Replies: 2}, 1.549524},
		{candidate{ThreadID: 5, UserID: 1, Topics: "study", CreatedAt: ago(2), SameFaculty: true, SameCampus: true, Followed: true, Views: 60, Likes: 5, Replies: 1}, 5.898805},
		{candidate{ThreadID: 6, UserID: 6, Topics: "gaming", CreatedAt: ago(10), Views: 1500, Likes: 190, Replies: 41, Shares: 22, Saves: 8}, 0.005455},
		{candidate{ThreadID: 7, UserID: 7, Topics: "study", CreatedAt: ago(6), SameCampus: true, LikedByFollowed: 4, Views: 340, Likes: 52, Replies: 31, Shares: 4, Saves: 6}, 3.547760},
		{candidate{ThreadID: 8, UserID: 8, Topics: "market", CreatedAt: ago(20), SameCampus: true, Followed: true, Views: 180, Likes: 3, Replies: 2, Saves: 2}, 0.366672},
	}
	pool := make([]candidate, len(samples))
	for i, s := range samples {
		pool[i] = s.candidate
		got := s.value(h) / (1 + now.Sub(s.CreatedAt).Hours()/forYouHalfLife)
		if math.Abs(got-s.score) > 1e-6 {
			t.Errorf("post %d: score %f, want %f", s.ThreadID, got, s.score)
		}
	}
	got := rankedIDs(rankForYou(99, pool, h, now))
	want := []uint{1, 3, 7, 4, 5, 2, 8, 6}
	for i := range want {
		if i >= len(got) || got[i] != want[i] {
			t.Fatalf("order %v, want %v", got, want)
		}
	}
}

func TestOnePersonNeverAppearsTwiceWithinThreePlaces(t *testing.T) {
	now := time.Now()
	author := map[uint]uint{}
	var pool []candidate
	for id := uint(1); id <= 30; id++ {
		// Person 1 has the six best posts; nine others have the rest.
		author[id] = 1
		if id > 6 {
			author[id] = 2 + id%9
		}
		pool = append(pool, candidate{ThreadID: id, UserID: author[id], CreatedAt: now.Add(-time.Hour), Replies: float64(31 - id), Views: 500})
	}
	order := rankedIDs(rankForYou(99, pool, nil, now))
	if len(order) != 30 {
		t.Fatalf("got %d posts, want 30", len(order))
	}
	for i := range order {
		for j := i + 1; j <= min(i+3, len(order)-1); j++ {
			if author[order[i]] == author[order[j]] {
				t.Errorf("person %d is at places %d and %d", author[order[i]], i+1, j+1)
			}
		}
	}
}

func TestPostAndItsRepostCountAsOne(t *testing.T) {
	now, original := time.Now(), uint(1)
	order := rankedIDs(rankForYou(99, []candidate{
		{ThreadID: 1, UserID: 1, CreatedAt: now.Add(-time.Hour)},
		{ThreadID: 2, UserID: 2, CreatedAt: now.Add(-time.Hour), RepostOf: &original, Followed: true},
	}, nil, now))
	if len(order) != 1 || order[0] != 2 {
		t.Errorf("got %v, want only the repost by a followed person", order)
	}
}

func TestPlaceFiveIsForANewVoice(t *testing.T) {
	now := time.Now()
	var pool []candidate
	for id := uint(1); id <= 10; id++ {
		pool = append(pool, candidate{ThreadID: id, UserID: id, CreatedAt: now.Add(-time.Hour), Followed: true, Likes: 90, Replies: 50, Views: 300})
	}
	pool = append(pool, candidate{ThreadID: 11, UserID: 11, CreatedAt: now.Add(-5 * time.Hour), Views: 3})
	if order := rankedIDs(rankForYou(99, pool, nil, now)); order[4] != 11 {
		t.Errorf("place 5 is %d, want the new voice: %v", order[4], order)
	}
	// The student's own new post is on top, not held for place five.
	pool[10].UserID = 99
	if order := rankedIDs(rankForYou(99, pool, nil, now)); order[0] != 11 {
		t.Errorf("own new post is not first: %v", order)
	}
}

func TestSeenAndHiddenLowerThePlace(t *testing.T) {
	now := time.Now()
	same := func(id uint, seen int, topics string) candidate {
		return candidate{ThreadID: id, UserID: id, CreatedAt: now.Add(-10 * time.Hour), Likes: 20, Replies: 5, Views: 100, Seen: seen, Topics: topics}
	}
	order := rankedIDs(rankForYou(99, []candidate{same(1, 3, ""), same(2, 2, ""), same(3, 1, ""), same(4, 0, ""), same(5, 0, "c7")},
		history{"xc7": {Points: 1}}, now))
	if len(order) != 4 || order[0] != 4 || order[1] != 3 || order[2] != 5 || order[3] != 2 {
		t.Errorf("got %v, want unseen, seen once, hidden topic, seen twice, and never the post seen three times", order)
	}
}

func TestAPostHasHalfItsScoreAfterTwelveHours(t *testing.T) {
	now := time.Now()
	// The fresh post would lose against twice its own worth at twelve hours, and win a moment later.
	quiet := candidate{ThreadID: 1, UserID: 1, CreatedAt: now, Views: 100}
	strong := candidate{ThreadID: 2, UserID: 2, Views: 100, Likes: 60, Replies: 30, Shares: 10, Saves: 10, Followed: true, SameFaculty: true}
	even := (strong.value(nil)/quiet.value(nil) - 1) * 12 // hours until both are worth the same
	for _, check := range []struct {
		hours float64
		first uint
	}{{even - 0.1, 2}, {even + 0.1, 1}} {
		strong.CreatedAt = now.Add(-time.Duration(check.hours * float64(time.Hour)))
		if order := rankedIDs(rankForYou(99, []candidate{quiet, strong}, nil, now)); order[0] != check.first {
			t.Errorf("after %.1f hours post %d is first, want %d", check.hours, order[0], check.first)
		}
	}
}

func TestNewVoiceLimits(t *testing.T) {
	now := time.Now()
	for name, c := range map[string]struct {
		candidate
		want bool
	}{
		"few views, new":   {candidate{Views: newVoiceViews - 1, CreatedAt: now.Add(-newVoiceMaxAge + time.Minute)}, true},
		"too many views":   {candidate{Views: newVoiceViews, CreatedAt: now.Add(-time.Hour)}, false},
		"older than hours": {candidate{Views: 1, CreatedAt: now.Add(-newVoiceMaxAge)}, false},
	} {
		var pool []candidate
		for id := uint(1); id <= 10; id++ {
			pool = append(pool, candidate{ThreadID: id, UserID: id, CreatedAt: now, Followed: true, SameFaculty: true, Likes: 90, Replies: 50, Views: 300})
		}
		c.ThreadID, c.UserID, c.Reports = 11, 11, 5
		if order := rankedIDs(rankForYou(99, append(pool, c.candidate), nil, now)); (order[newVoicePlace-1] == 11) != c.want {
			t.Errorf("%s: order %v, on place five: want %v", name, order, c.want)
		}
	}
}

// In a rush the newest posts come first for the whole visit, without repeats, and nobody waits long.
func TestForYouInARushIsNewestFirst(t *testing.T) {
	db, c := testdb.Open(t)
	repo := NewThreadRepository(db, db, c).(*threadCached)
	for _, sql := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 9) i",
		"INSERT INTO threads (thread_id, user_id, content, like_count, comment_count, created_at) SELECT i, 1 + i % 8, 'x', 50 - 5 * i, 50 - 5 * i, now() - interval '1 day' + i * interval '1 minute' FROM generate_series(1, 9) i",
	} {
		if err := db.Exec(sql).Error; err != nil {
			t.Fatal(err)
		}
	}
	for range forYouAtOnce {
		repo.ranking <- struct{}{}
	}
	page, err := repo.ForYou(t.Context(), 9, "", 5)
	if err != nil {
		t.Fatal(err)
	}
	<-repo.ranking // there is room again, but this visit keeps its order
	next, err := repo.ForYou(t.Context(), 9, page.NextCursor, 5)
	if err != nil {
		t.Fatal(err)
	}
	want := uint(9)
	for _, post := range append(page.Threads, next.Threads...) {
		if post.ThreadID != want {
			t.Fatalf("post %d, want %d", post.ThreadID, want)
		}
		want--
	}
	if want != 0 {
		t.Errorf("%d posts are missing", want)
	}
}
