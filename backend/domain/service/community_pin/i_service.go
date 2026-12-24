package communitypinsvciface

type ICommunityPinService interface {
	Pin(userID, communityID uint) error
	Unpin(userID, communityID uint) error
}
