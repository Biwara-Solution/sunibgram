package helper

import (
	usermodel "github.com/sunibgram/domain/model/user"
	userrepoiface "github.com/sunibgram/domain/repository/user"
)

// PeoplePage reads one page of the people in ids, in the order of ids.
func PeoplePage(users userrepoiface.IUserRepository, ids []uint, page, limit int) ([]usermodel.User, error) {
	page, limit = NormalizePageLimit(page, limit, 20)
	start := min((page-1)*limit, len(ids))
	ids = ids[start:min(start+limit, len(ids))]
	found, err := users.FindByIDs(ids)
	if err != nil {
		return nil, err
	}
	byID := make(map[uint]usermodel.User, len(found))
	for _, user := range found {
		byID[user.UserID] = user
	}
	people := make([]usermodel.User, 0, len(ids))
	for _, id := range ids {
		if user, ok := byID[id]; ok {
			people = append(people, user)
		}
	}
	return people, nil
}
