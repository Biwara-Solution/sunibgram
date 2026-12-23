package infrarepoShared

import "fmt"

// Tag key builders for reverse-index invalidation (cache phase 2).
//
// Convention: `tag:<entity>:<id>[:scope]`. Tag namespace is prefixed `tag:`
// so it never collides with cached data keys. Scope segment is optional and
// used when one entity has multiple disjoint invalidation surfaces (e.g.
// a user's feed pages vs the same user's foryou source caches).
//
// Add new builders here. Never inline tag-string construction at call sites.

// EventListsTag covers event:list:*, event:approved:list:*,
// event:pending:list:*. One tag for all three because they always invalidate
// together on event Save/Update/Delete.
func EventListsTag() string {
	return "tag:event:lists"
}

// FollowListUserTag covers follows:user:<uid>:<listType>:* for one user's
// following or followers list pages. listType is "following" or "followers".
// Replaces DeleteByPattern("follows:user:<uid>:<type>:*") in
// follow_repository.invalidateFollowLists.
func FollowListUserTag(userID uint, listType string) string {
	return fmt.Sprintf("tag:follows:user:%d:%s", userID, listType)
}

// FollowListGlobalTag covers every cached follow-list page across all users.
// Registered alongside FollowListUserTag(uid, type) at each Set site.
func FollowListGlobalTag() string {
	return "tag:follows:user:global"
}

// CommunityMembersTag covers community:members:<cid>:*, community:users:<cid>:*,
// community:about:<cid>:*, community:about:topmembers:<cid>:* for one
// community. All four families invalidate together on member join/leave/role
// change.
func CommunityMembersTag(communityID uint) string {
	return fmt.Sprintf("tag:community:members:%d", communityID)
}

// CommunityMembersGlobalTag covers community user listings across ALL
// communities. Used by follow/unfollow which changes is_following on every
// community's user listing the followed user appears in. Coarser than
// enumerating affected communities; correctness == broader blast radius.
func CommunityMembersGlobalTag() string {
	return "tag:community:members:global"
}

// CommunityListsGlobalTag covers community:joined:* + community:created:*
// across all users. Used on community delete which invalidates every user's
// lists.
func CommunityListsGlobalTag() string {
	return "tag:community:lists:global"
}

// CommunityIDGlobalTag covers community:id:v2:* (every cached community
// detail). Used by user_profile_repository when avatar/profile changes affect
// embedded creator/member profiles snapshotted in cached community details.
func CommunityIDGlobalTag() string {
	return "tag:community:id:global"
}

// NotificationSenderGlobalTag covers notification:sender:<uid> across all users.
func NotificationSenderGlobalTag() string {
	return "tag:notification:sender:global"
}

// PollUserVotesTag covers poll:<pollID>:user:*. Registered at every
// threadpollrepo.PollUserVoteKey Set. Replaces DeleteByPattern in ThreadPollRepository.Delete.
func PollUserVotesTag(pollID uint) string {
	return fmt.Sprintf("tag:poll:%d:user-votes", pollID)
}

// FacultyListTag covers faculty:list:page:*:limit:* (paginated faculty lists).
// Registered at FacultyRepository.FindAll Set site.
func FacultyListTag() string {
	return "tag:faculty:list"
}

// TrendingHashtagsTag covers trending_hashtags:* (the trending list cache
// family). Single tag for the family.
func TrendingHashtagsTag() string {
	return "tag:trending-hashtags"
}

// ReportsIDTag covers reports:id:* (paginated reports list cache).
func ReportsIDTag() string {
	return "tag:reports:id"
}

// CommunityRequestsGlobalTag covers community:requests:* across all communities.
// Used by user_profile_service for blanket
// invalidation when enumerating affected communities is impractical.
func CommunityRequestsGlobalTag() string {
	return "tag:community:requests:global"
}

// ExploreGlobalTag covers every explore:* cache key (search, top, latest,
// people, communities, suggested_people). One tag for the family.
func ExploreGlobalTag() string {
	return "tag:explore:global"
}

// CommunityListsByUserTag covers community:created:<uid>:* and
// community:joined:<uid>:* for one user's community membership listings.
func CommunityListsByUserTag(userID uint) string {
	return fmt.Sprintf("tag:community:lists:user:%d", userID)
}

// CommunityRequestsTag covers community:requests:<cid>:* for one community's
// pending-join-request list.
func CommunityRequestsTag(communityID uint) string {
	return fmt.Sprintf("tag:community:requests:%d", communityID)
}

// CommunityPinsUserTag covers community:pins:user:<uid>:* for one user's
// pinned-communities list.
func CommunityPinsUserTag(userID uint) string {
	return fmt.Sprintf("tag:community:pins:user:%d", userID)
}

// EventJoinedUserTag covers event:joined:user:<uid>:* for one user's
// joined-events list.
func EventJoinedUserTag(userID uint) string {
	return fmt.Sprintf("tag:event:joined:user:%d", userID)
}

// EventPinsUserTag covers event:pins:user:<uid>:* for one user's pinned-events list.
func EventPinsUserTag(userID uint) string {
	return fmt.Sprintf("tag:event:pins:user:%d", userID)
}

// FeedbackListTag covers feedback:list:* (paginated feedback list cache across
// type/status filters). Registered at FeedbackRepository.FindAll Set sites.
func FeedbackListTag() string {
	return "tag:feedback:list"
}

// TrendingHistoryGlobalTag covers trending:snapshot:* + trending:user-history:*
// across all users. Invalidated by the weekly trending snapshot scheduler on
// UpsertWeek so every cached history-page and snapshot row goes fresh.
func TrendingHistoryGlobalTag() string {
	return "tag:trending:history:global"
}

// TrendingUserHistoryTag covers trending:user-history:<uid>:* and
// trending:available-months:<uid> for one user. Registered alongside
// TrendingHistoryGlobalTag so scheduler upserts hit both surfaces.
func TrendingUserHistoryTag(userID uint) string {
	return fmt.Sprintf("tag:trending:history:user:%d", userID)
}

// FollowViewerTag covers cache keys that reflect one viewer's follow graph:
// follow:mutual:<viewer>:* and trending:mutual-search:<viewer>:*. Invalidated
// on Follow/Unfollow involving the viewer (as follower or following).
func FollowViewerTag(userID uint) string {
	return fmt.Sprintf("tag:follow:viewer:%d", userID)
}
