package threadrepo

import (
	"sort"
	"time"
)

// Every number that shapes For you is in this file.
const (
	forYouMaxAge      = 7 * 24 * time.Hour
	forYouHalfLife    = 6.0 // hours
	forYouFresh       = 15 * time.Minute
	forYouFreshPlaces = 5
	forYouAuthorGap   = 3
	forYouMaxPosts    = 500
)

var forYouSourceWeight = map[string]float64{"follow": 1, "community": 0.8, "campus": 0.7, "new": 0.5}

type candidate struct {
	ThreadID         uint
	UserID           uint
	OriginalThreadID *uint
	CreatedAt        time.Time
	Points           float64
	Source           string
	score            float64
}

// rankForYou orders the pool: a few posts from the last minutes, then the highest score. A post
// and its repost count as one, and one person never appears twice within three places.
func rankForYou(pool []candidate, now time.Time) []uint {
	best := make(map[uint]candidate, len(pool))
	for _, c := range pool {
		age := now.Sub(c.CreatedAt)
		c.score = (c.Points + 1) * forYouSourceWeight[c.Source] / (1 + age.Hours()/forYouHalfLife)
		post := c.ThreadID
		if c.OriginalThreadID != nil {
			post = *c.OriginalThreadID
		}
		if old, ok := best[post]; !ok || c.score > old.score || (c.score == old.score && c.ThreadID < old.ThreadID) {
			best[post] = c
		}
	}
	list := make([]candidate, 0, len(best))
	for _, c := range best {
		list = append(list, c)
	}
	sort.Slice(list, func(i, j int) bool {
		if list[i].score != list[j].score {
			return list[i].score > list[j].score
		}
		return list[i].ThreadID > list[j].ThreadID
	})
	fresh := make([]candidate, 0)
	for _, c := range list {
		if now.Sub(c.CreatedAt) < forYouFresh {
			fresh = append(fresh, c)
		}
	}
	sort.Slice(fresh, func(i, j int) bool { return fresh[i].ThreadID > fresh[j].ThreadID })
	fresh = fresh[:min(len(fresh), forYouFreshPlaces)]
	onTop := make(map[uint]bool, len(fresh))
	for _, c := range fresh {
		onTop[c.ThreadID] = true
	}
	for _, c := range list {
		if !onTop[c.ThreadID] {
			fresh = append(fresh, c)
		}
	}
	return spreadAuthors(fresh)
}

func spreadAuthors(list []candidate) []uint {
	ids := make([]uint, 0, min(len(list), forYouMaxPosts))
	lastPlace := make(map[uint]int)
	for len(list) > 0 && len(ids) < forYouMaxPosts {
		pick := 0
		for i, c := range list {
			if place, shown := lastPlace[c.UserID]; !shown || len(ids)-place >= forYouAuthorGap {
				pick = i
				break
			}
		}
		lastPlace[list[pick].UserID] = len(ids)
		ids = append(ids, list[pick].ThreadID)
		list = append(list[:pick], list[pick+1:]...)
	}
	return ids
}
