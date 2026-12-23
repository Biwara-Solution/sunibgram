package threadrepo

import (
	"math"
	"sort"
	"strconv"
	"strings"
	"time"

	threadmodel "github.com/sunibgram/domain/model/thread"
)

// Every number that shapes For you is in this file. For each post the feed guesses what the
// student will do, multiplies each guess by what that action is worth, and lowers the sum with age
// and with every time the student already saw the post.
const (
	forYouMaxPosts  = 500
	forYouMaxAge    = 7 * 24 * time.Hour
	forYouHalfLife  = 12.0 // hours
	forYouOwnFirst  = 15 * time.Minute
	forYouAuthorGap = 4 // the same person again after three others
	forYouMaxSeen   = 3

	newVoicePlace  = 5
	newVoiceMaxAge = 6 * time.Hour
	newVoiceViews  = 30

	worthReply, worthShare, worthFollow, worthSave = 8.0, 5.0, 5.0, 4.0
	worthProfile, worthTime, worthLike             = 2.0, 2.0, 1.0
	costSkip, costHide, costReport                 = 3.0, 8.0, 20.0

	// What the student did, looking back 12 weeks. Newer actions count more.
	historyMaxAge                             = 12 * 7 * 24 * time.Hour
	pointsReply, pointsShare, pointsLike      = 3, 2, 1
	pointsStay, pointsPass                    = 1.0, -0.1
	staySeconds                               = 10
	last15Min, lastHour, lastWeek, lastMonth  = 2.0, 1.75, 1.5, 1.25
	halfCloseness, halfInterest, halfSharedBy = 10.0, 8.0, 2.0
	oftenReplies                              = 3
	viewsAssumed                              = 40.0
)

var seenFactor = [forYouMaxSeen]float64{1, 0.35, 0.1}

// candidate is one post in the pool. The counts belong to the post behind a repost.
type candidate struct {
	ThreadID, UserID uint
	RepostOf         *uint
	CommunityID      *uint
	Topics           string // keys of topicsSQL, separated by a space
	CreatedAt        time.Time
	Likes, Replies   float64
	Shares, Saves    float64
	Views, Reports   float64
	LikedByFollowed  int
	Seen             int
	Followed         bool
	SameFaculty      bool
	SameCampus       bool
	InMyCommunity    bool
	Popular          bool

	score float64
}

// history is what the student did before: points per person ("p<id>") and per topic, and what
// they marked Not interested ("x" before the same keys).
type history map[string]struct{ Points, Replies float64 }

type rankedPost struct {
	ID     uint                   `json:"i"`
	Reason threadmodel.FeedReason `json:"r"`
}

func chance(x float64) float64 { return 1 / (1 + math.Exp(-x)) }

// partOf goes from 0 to 1 and is a half when x equals half.
func partOf(x, half float64) float64 { return x / (x + half) }

func (c candidate) value(h history) float64 {
	person := "p" + strconv.FormatUint(uint64(c.UserID), 10)
	var topicPoints, hidden float64
	if _, ok := h["x"+person]; ok {
		hidden = 1
	}
	for _, topic := range strings.Fields(c.Topics) {
		topicPoints += h[topic].Points
		if _, ok := h["x"+topic]; ok {
			hidden = 1
		}
	}
	close := partOf(h[person].Points, halfCloseness)
	interest := partOf(max(topicPoints, 0), halfInterest)
	friends := partOf(float64(c.LikedByFollowed), halfSharedBy)
	place, followed := 0.0, 0.0
	if c.SameFaculty {
		place = 1
	} else if c.SameCampus {
		place = 0.5
	}
	if c.Followed {
		followed = 1
	}
	// How others reacted per view, evened out while few people have seen the post.
	rate := func(count, assumed, high float64) float64 {
		return min(1, (count+assumed)/(c.Views+viewsAssumed)/high)
	}
	follow := 0.0
	if !c.Followed {
		follow = chance(-5 + 1.8*friends + 1.2*interest + 0.6*place)
	}
	value := worthReply*chance(-4+2.2*close+1.2*interest+0.8*friends+0.5*place+0.6*followed+1.4*rate(c.Replies, 1, 0.08)) +
		worthLike*chance(-2.6+1.8*close+1.2*interest+0.6*friends+0.4*place+0.5*followed+1.4*rate(c.Likes, 2, 0.2)) +
		worthShare*chance(-4.2+1.2*close+1.0*interest+0.8*friends+0.3*place+0.4*followed+1.4*rate(c.Shares, 0.5, 0.04)) +
		worthSave*chance(-4+1.0*close+1.3*interest+0.4*friends+0.2*place+0.2*followed+1.4*rate(c.Saves, 0.5, 0.06)) +
		worthFollow*follow +
		worthProfile*chance(-3.6+0.8*close+0.9*friends+0.7*interest+0.4*place-0.6*followed) +
		worthTime*chance(-1.8+1.3*close+1.5*interest+0.4*friends+0.8*rate(c.Replies, 1, 0.08)) -
		costSkip*chance(-1-1.6*close-1.2*interest-0.5*followed+3.5*hidden) -
		costHide*chance(-3.6-1.4*close-1.4*interest-0.5*followed+3.5*hidden) -
		costReport*chance(-6.5-1.5*close-0.5*followed+2.5*min(1, c.Reports/(c.Views+viewsAssumed)/0.01))
	return max(0.01, value)
}

// reason is the line a student reads under "Why you see this".
func (c candidate) reason(h history) threadmodel.FeedReason {
	switch person := "p" + strconv.FormatUint(uint64(c.UserID), 10); {
	case h[person].Replies >= oftenReplies:
		return threadmodel.FeedReason{Kind: threadmodel.ReasonReplies}
	case c.InMyCommunity:
		return threadmodel.FeedReason{Kind: threadmodel.ReasonCommunity}
	case c.Followed:
		return threadmodel.FeedReason{Kind: threadmodel.ReasonFollowing}
	case c.LikedByFollowed > 0:
		return threadmodel.FeedReason{Kind: threadmodel.ReasonFriends, Count: c.LikedByFollowed}
	case c.SameFaculty:
		return threadmodel.FeedReason{Kind: threadmodel.ReasonFaculty}
	case c.Popular:
		return threadmodel.FeedReason{Kind: threadmodel.ReasonPopular}
	}
	return threadmodel.FeedReason{Kind: threadmodel.ReasonNew}
}

// rankForYou orders the pool. What the student just posted comes first, then the highest score. A
// post and its repost count as one.
func rankForYou(viewerID uint, pool []candidate, h history, now time.Time) []rankedPost {
	best := make(map[uint]candidate, len(pool))
	for _, c := range pool {
		if c.Seen >= forYouMaxSeen {
			continue
		}
		c.score = c.value(h) / (1 + max(0, now.Sub(c.CreatedAt).Hours())/forYouHalfLife) * seenFactor[c.Seen]
		if c.UserID == viewerID {
			c.score = math.Inf(1)
		}
		post := c.ThreadID
		if c.RepostOf != nil {
			post = *c.RepostOf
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

	ranked := make([]rankedPost, 0, min(len(list), forYouMaxPosts))
	lastPlace := make(map[uint]int)
	for len(list) > 0 && len(ranked) < forYouMaxPosts {
		near := func(c candidate) bool {
			place, shown := lastPlace[c.UserID]
			return shown && len(ranked)-place < forYouAuthorGap
		}
		pick := -1
		if len(ranked) == newVoicePlace-1 {
			pick = firstWhere(list, func(c candidate) bool {
				return c.UserID != viewerID && c.Views < newVoiceViews && now.Sub(c.CreatedAt) < newVoiceMaxAge && !near(c)
			})
		}
		if pick < 0 {
			pick = max(0, firstWhere(list, func(c candidate) bool { return !near(c) }))
		}
		lastPlace[list[pick].UserID] = len(ranked)
		ranked = append(ranked, rankedPost{ID: list[pick].ThreadID, Reason: list[pick].reason(h)})
		list = append(list[:pick], list[pick+1:]...)
	}
	return ranked
}

func firstWhere(list []candidate, ok func(candidate) bool) int {
	for i, c := range list {
		if ok(c) {
			return i
		}
	}
	return -1
}
