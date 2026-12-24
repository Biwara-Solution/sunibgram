package threadpinsvciface

type IThreadPinService interface {
	Pin(userID, threadID uint) error
	Unpin(userID, threadID uint) error
	// PinnedThreadID is the post on top of a profile, or 0.
	PinnedThreadID(userID uint) (uint, error)
}
