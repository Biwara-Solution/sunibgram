package notificationdto

import (
	notificationmodel "github.com/sunibgram/domain/model/notification"
	dtoutils "github.com/sunibgram/webapi/dto/_shared"
	eventdto "github.com/sunibgram/webapi/dto/event"
)

type ActorResponse struct {
	UserID      uint   `json:"user_id"`
	Username    string `json:"username"`
	AvatarURL   string `json:"avatar_url"`
	IsPrivate   bool   `json:"is_private"`
	IsFollowing bool   `json:"is_following"`
}

type NotificationResponse struct {
	ID          uint                   `json:"id"`
	Type        string                 `json:"type"`
	ReferenceID uint                   `json:"reference_id"`
	CreatedAt   dtoutils.FormattedTime `json:"created_at"`
	IsNew       bool                   `json:"is_new"`
	Actor       ActorResponse          `json:"actor"`
	Others      int                    `json:"others"`
	Text        string                 `json:"text,omitempty"`
	HasMedia    bool                   `json:"has_media,omitempty"`
	Title       string                 `json:"title,omitempty"`
	EventID     string                 `json:"event_id,omitempty"`
	EventStart  *eventdto.EventTime    `json:"event_start,omitempty"`
}

type ListMeta struct {
	NextCursor string `json:"next_cursor,omitempty"`
	NewSince   int64  `json:"new_since"` // microseconds
}

type ListResponse struct {
	Data []NotificationResponse `json:"data"`
	Meta ListMeta               `json:"meta"`
}

type CountResponse struct {
	Count int `json:"count"`
}

func ToListResponse(page notificationmodel.Page) ListResponse {
	data := make([]NotificationResponse, len(page.Items))
	for i, n := range page.Items {
		data[i] = NotificationResponse{
			ID: n.ID, Type: n.Type, ReferenceID: n.ReferenceID, CreatedAt: dtoutils.Wrap(n.CreatedAt), IsNew: n.IsNew,
			Actor: ActorResponse{
				UserID: n.ActorID, Username: n.ActorName, AvatarURL: n.ActorAvatar, IsPrivate: n.ActorPrivate, IsFollowing: n.IsFollowing,
			},
			Others: n.Others, Text: n.Text, HasMedia: n.HasMedia, Title: n.Title, EventID: n.EventID,
		}
		if n.EventID != "" {
			data[i].EventStart = &eventdto.EventTime{Time: n.EventStart}
		}
	}
	return ListResponse{Data: data, Meta: ListMeta{NextCursor: page.NextCursor, NewSince: page.NewSince.UnixMicro()}}
}
