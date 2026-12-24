package threaduc_test

import (
	"context"
	"strings"
	"testing"

	threaduc "github.com/sunibgram/application/usecase/thread"
	threadpollmodel "github.com/sunibgram/domain/model/thread_poll"
	threadsvciface "github.com/sunibgram/domain/service/thread"
)

// These are refused before anything is read, so the service needs no database.
func TestNewPostIsRefused(t *testing.T) {
	service := threaduc.NewThreadService(nil, nil, nil, nil, nil, nil, nil, nil, nil, nil)
	id := uint(1)
	for want, post := range map[string]threadsvciface.NewPost{
		"post is empty":                                    {Content: " \n "},
		"content must be 500 characters or less":           {Content: strings.Repeat("é", 501)},
		"invalid reply_permission":                         {Content: "hi", ReplyPermission: "NOBODY"},
		"reply_permission can only be set on root threads": {Content: "hi", ReplyPermission: "MUTUAL", ParentID: &id},
		"polls are only allowed on post-type threads":      {Poll: &threadpollmodel.ThreadPoll{}, ParentID: &id},
		"a 24-hour post cannot have a poll":                {Poll: &threadpollmodel.ThreadPoll{}, ForADay: true},
		"a reply cannot quote a post":                      {Content: "hi", ParentID: &id, QuoteID: &id},
		"a reply goes to the community of its post":        {Content: "hi", CommunityID: &id, ParentID: &id},
		"a post in a community cannot be a 24-hour post":   {Content: "hi", CommunityID: &id, ForADay: true},
		"members can reply in a community":                 {Content: "hi", CommunityID: &id, ReplyPermission: "FOLLOWING"},
	} {
		if _, err := service.Create(context.Background(), 1, post); err == nil || err.Error() != want {
			t.Errorf("%+v: %v, want %q", post, err, want)
		}
	}
}
