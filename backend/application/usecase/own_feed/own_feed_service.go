package ownfeeduc

import (
	"context"
	"errors"

	"github.com/sunibgram/application/helper"
	ownfeedmodel "github.com/sunibgram/domain/model/own_feed"
	threadmodel "github.com/sunibgram/domain/model/thread"
	usermodel "github.com/sunibgram/domain/model/user"
	ownfeedrepoiface "github.com/sunibgram/domain/repository/own_feed"
	threadrepoiface "github.com/sunibgram/domain/repository/thread"
	userrepoiface "github.com/sunibgram/domain/repository/user"
	ownfeedsvciface "github.com/sunibgram/domain/service/own_feed"
)

type OwnFeedService struct {
	feeds   ownfeedrepoiface.IOwnFeedRepository
	threads threadrepoiface.IThreadRepository
	users   userrepoiface.IUserRepository
}

func NewOwnFeedService(feeds ownfeedrepoiface.IOwnFeedRepository, threads threadrepoiface.IThreadRepository, users userrepoiface.IUserRepository) ownfeedsvciface.IOwnFeedService {
	return &OwnFeedService{feeds: feeds, threads: threads, users: users}
}

func (s *OwnFeedService) Save(feed *ownfeedmodel.Feed) error {
	if err := feed.Clean(); err != nil {
		return err
	}
	if feed.FeedID != 0 {
		if err := s.checkOwner(feed.UserID, feed.FeedID); err != nil {
			return err
		}
	} else if err := s.checkRoom(feed.UserID); err != nil {
		return err
	}
	return s.feeds.Save(feed)
}

func (s *OwnFeedService) Delete(userID, feedID uint) error {
	if err := s.checkOwner(userID, feedID); err != nil {
		return err
	}
	return s.feeds.Delete(feedID)
}

func (s *OwnFeedService) checkOwner(userID, feedID uint) error {
	feed, err := s.feeds.Find(userID, feedID)
	if err == nil && feed.UserID != userID {
		return errors.New("forbidden")
	}
	return err
}

func (s *OwnFeedService) checkRoom(userID uint) error {
	feeds, err := s.feeds.List(userID)
	if err == nil && len(feeds) >= ownfeedmodel.MaxPerUser {
		return errors.New("feed limit reached")
	}
	return err
}

func (s *OwnFeedService) Get(viewerID, feedID uint) (*ownfeedmodel.Feed, []usermodel.User, error) {
	feed, err := s.feeds.Find(viewerID, feedID)
	if err != nil || feed.UserID != viewerID || len(feed.PeopleIDs) == 0 {
		return feed, nil, err
	}
	people, err := s.users.FindByIDs(feed.PeopleIDs)
	return feed, people, err
}

func (s *OwnFeedService) List(userID uint) ([]ownfeedmodel.Feed, []string, error) {
	feeds, err := s.feeds.List(userID)
	if err != nil {
		return nil, nil, err
	}
	order, err := s.feeds.Order(userID)
	return feeds, order, err
}

func (s *OwnFeedService) SetOrder(userID uint, order []string) error {
	if len(order) > ownfeedmodel.MaxOrder {
		return errors.New("too many feeds")
	}
	for _, key := range order {
		if len(key) > 20 {
			return errors.New("invalid feed")
		}
	}
	return s.feeds.SetOrder(userID, order)
}

func (s *OwnFeedService) SetAdded(userID, feedID uint, added bool) error {
	if !added {
		return s.feeds.Remove(userID, feedID)
	}
	feed, err := s.feeds.Find(userID, feedID)
	if err != nil {
		return err
	}
	if feed.UserID == userID || feed.Added {
		return nil
	}
	if err := s.checkRoom(userID); err != nil {
		return err
	}
	return s.feeds.Add(userID, feedID)
}

func (s *OwnFeedService) Posts(ctx context.Context, viewerID, feedID uint, cursor string, limit int) (*threadmodel.Page, error) {
	feed, err := s.feeds.Find(viewerID, feedID)
	if err != nil {
		return nil, err
	}
	return s.threads.List(ctx, viewerID, threadmodel.ListFilter{
		AnyTopic: feed.Topics,
		OrBy:     feed.PeopleIDs,
		Types:    []threadmodel.ThreadType{threadmodel.ThreadTypePost},
	}, cursor, helper.NormalizeLimit(limit, 20))
}
