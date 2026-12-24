package ownfeedsvciface

import (
	"context"

	ownfeedmodel "github.com/sunibgram/domain/model/own_feed"
	threadmodel "github.com/sunibgram/domain/model/thread"
	usermodel "github.com/sunibgram/domain/model/user"
)

type IOwnFeedService interface {
	// Save makes a feed, or changes it when it has an id.
	Save(feed *ownfeedmodel.Feed) error
	Delete(userID, feedID uint) error
	// Get returns the people of the feed only to its owner.
	Get(viewerID, feedID uint) (*ownfeedmodel.Feed, []usermodel.User, error)
	// List also returns the order the student gave to their feeds.
	List(userID uint) ([]ownfeedmodel.Feed, []string, error)
	SetOrder(userID uint, order []string) error
	// SetAdded adds someone else's shared feed to the student's list, or takes it out.
	SetAdded(userID, feedID uint, added bool) error
	Posts(ctx context.Context, viewerID, feedID uint, cursor string, limit int) (*threadmodel.Page, error)
}
