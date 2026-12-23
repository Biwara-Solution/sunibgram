package threadpinrepoiface

import threadpinmodel "github.com/sunibgram/domain/model/thread_pin"

type IThreadPinRepository interface {
	Pin(pin *threadpinmodel.ThreadPin) error
	Unpin(userID, threadID uint) error
	ExistsPin(userID, threadID uint) (bool, error)
	FindPinnedByUserID(userID uint) (*threadpinmodel.ThreadPin, error)
}
