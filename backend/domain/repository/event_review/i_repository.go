package eventreviewrepoiface

import eventreviewmodel "github.com/sunibgram/domain/model/event_review"

type IEventReviewRepository interface {
	FindByEventIDs(eventIDs []string) (map[string][]eventreviewmodel.EventReview, error)
}
