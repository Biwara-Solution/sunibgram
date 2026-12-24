package ownfeedrepoiface

import ownfeedmodel "github.com/sunibgram/domain/model/own_feed"

type IOwnFeedRepository interface {
	// Save makes the feed, or changes it when it has an id. People who do not exist, and people the
	// owner blocked or who blocked the owner, are left out.
	Save(feed *ownfeedmodel.Feed) error
	Delete(feedID uint) error
	// Find returns a feed the viewer may open: their own, or one that is shared.
	Find(viewerID, feedID uint) (*ownfeedmodel.Feed, error)
	// List returns the viewer's own feeds and those they added, oldest first.
	List(viewerID uint) ([]ownfeedmodel.Feed, error)
	Add(viewerID, feedID uint) error
	Remove(viewerID, feedID uint) error
	Order(userID uint) ([]string, error)
	SetOrder(userID uint, order []string) error
}
