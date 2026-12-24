package userblocksvciface

import (
	usermodel "github.com/sunibgram/domain/model/user"
)

type IUserBlockService interface {
	Block(blockerID, blockedID uint) error
	Unblock(blockerID, blockedID uint) error
	GetBlockedUsers(userID uint, page, limit int) ([]usermodel.User, error)
}
