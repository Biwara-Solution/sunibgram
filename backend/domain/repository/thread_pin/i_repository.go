package threadpinrepoiface

type IThreadPinRepository interface {
	// Pin puts a post on top of the profile, in place of the one that was there.
	Pin(userID, threadID uint) error
	Unpin(userID, threadID uint) error
	// PinnedBy is the pinned post, or 0.
	PinnedBy(userID uint) (uint, error)
}
