package ownfeeddto

import (
	ownfeedmodel "github.com/sunibgram/domain/model/own_feed"
	utils "github.com/sunibgram/webapi/dto/_shared"
)

type SaveFeedRequest struct {
	Name     string   `json:"name"`
	Topics   []string `json:"topics"`
	People   []uint   `json:"people"`
	IsPublic bool     `json:"is_public"`
}

type FeedOrderRequest struct {
	Order []string `json:"order"`
}

// FeedResponse is a feed in the list of the reader.
type FeedResponse struct {
	ID        uint     `json:"id"`
	OwnerID   uint     `json:"owner_id"`
	OwnerName string   `json:"owner_name"`
	Name      string   `json:"name"`
	Topics    []string `json:"topics"`
	IsPublic  bool     `json:"is_public"`
	Added     bool     `json:"added"`
}

// OpenFeedResponse also says who is in it. Only the owner gets the names.
type OpenFeedResponse struct {
	FeedResponse
	PeopleCount int                    `json:"people_count"`
	People      []utils.PersonResponse `json:"people,omitempty"`
}

type FeedListResponse struct {
	Data  []FeedResponse `json:"data"`
	Order []string       `json:"order"`
}

func ToFeedResponse(f *ownfeedmodel.Feed) FeedResponse {
	return FeedResponse{
		ID:        f.FeedID,
		OwnerID:   f.UserID,
		OwnerName: f.OwnerName,
		Name:      f.Name,
		Topics:    f.Topics,
		IsPublic:  f.IsPublic,
		Added:     f.Added,
	}
}
