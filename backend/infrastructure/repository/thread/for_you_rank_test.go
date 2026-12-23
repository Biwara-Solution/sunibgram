package threadrepo

import (
	"testing"
	"time"
)

func TestOnePersonNeverAppearsTwiceWithinThreePlaces(t *testing.T) {
	now := time.Now()
	author := map[uint]uint{}
	var pool []candidate
	for id := uint(1); id <= 30; id++ {
		// Person 1 has the ten best posts; nine others have the rest.
		author[id] = 1
		if id > 10 {
			author[id] = 2 + id%9
		}
		pool = append(pool, candidate{ThreadID: id, UserID: author[id], CreatedAt: now.Add(-time.Hour), Points: float64(100 - id), Source: "campus"})
	}
	order := rankForYou(pool, now)
	if len(order) != 30 {
		t.Fatalf("got %d posts, want 30", len(order))
	}
	for i := range order {
		for j := i + 1; j < min(i+forYouAuthorGap, len(order)); j++ {
			if author[order[i]] == author[order[j]] {
				t.Errorf("person %d is at places %d and %d", author[order[i]], i+1, j+1)
			}
		}
	}
}

func TestPostAndItsRepostCountAsOne(t *testing.T) {
	now, original := time.Now(), uint(1)
	order := rankForYou([]candidate{
		{ThreadID: 1, UserID: 1, CreatedAt: now.Add(-time.Hour), Source: "new"},
		{ThreadID: 2, UserID: 2, CreatedAt: now.Add(-time.Hour), OriginalThreadID: &original, Source: "follow"},
	}, now)
	if len(order) != 1 || order[0] != 2 {
		t.Errorf("got %v, want only the repost by a followed person", order)
	}
}
