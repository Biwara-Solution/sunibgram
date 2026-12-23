package threaduc

import (
	communityrepoiface "github.com/sunibgram/domain/repository/community"
	communitymemberrepoiface "github.com/sunibgram/domain/repository/community_member"
	eventrepoiface "github.com/sunibgram/domain/repository/event"
	eventparticipantrepoiface "github.com/sunibgram/domain/repository/event_participant"
	followrepoiface "github.com/sunibgram/domain/repository/follow"
	hashtagrepoiface "github.com/sunibgram/domain/repository/hashtag"
	notificationusermuterepoiface "github.com/sunibgram/domain/repository/notification_user_mute"
	threadrepoiface "github.com/sunibgram/domain/repository/thread"
	userrepoiface "github.com/sunibgram/domain/repository/user"
	userblockrepoiface "github.com/sunibgram/domain/repository/user_block"
	usersettingsrepoiface "github.com/sunibgram/domain/repository/user_settings"
	hashtagsvciface "github.com/sunibgram/domain/service/hashtag"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
	threadsvciface "github.com/sunibgram/domain/service/thread"
)

type ThreadService struct {
	threadRepo     threadrepoiface.IThreadRepository
	hashtagRepo    hashtagrepoiface.IHashtagRepository
	eventRepo      eventrepoiface.IEventRepository
	eventPartRepo  eventparticipantrepoiface.IEventParticipantRepository
	hashtagService hashtagsvciface.IHashtagService
	communityRepo  communityrepoiface.ICommunityRepository
	memberRepo     communitymemberrepoiface.ICommunityMemberRepository
	settingsRepo   usersettingsrepoiface.IUserSettingsRepository
	followRepo     followrepoiface.IFollowRepository
	blockRepo      userblockrepoiface.IUserBlockRepository
	muteRepo       notificationusermuterepoiface.INotificationUserMuteRepository
	notification   notificationsvciface.INotificationService
	userRepo       userrepoiface.IUserRepository
}

func NewThreadService(
	threadRepo threadrepoiface.IThreadRepository,
	hashtagRepo hashtagrepoiface.IHashtagRepository,
	eventRepo eventrepoiface.IEventRepository,
	eventPartRepo eventparticipantrepoiface.IEventParticipantRepository,
	hashtagService hashtagsvciface.IHashtagService,
	communityRepo communityrepoiface.ICommunityRepository,
	memberRepo communitymemberrepoiface.ICommunityMemberRepository,
	settingsRepo usersettingsrepoiface.IUserSettingsRepository,
	followRepo followrepoiface.IFollowRepository,
	blockRepo userblockrepoiface.IUserBlockRepository,
	muteRepo notificationusermuterepoiface.INotificationUserMuteRepository,
	notification notificationsvciface.INotificationService,
	userRepo userrepoiface.IUserRepository,
) threadsvciface.IThreadService {
	return &ThreadService{
		threadRepo:     threadRepo,
		hashtagRepo:    hashtagRepo,
		eventRepo:      eventRepo,
		eventPartRepo:  eventPartRepo,
		hashtagService: hashtagService,
		communityRepo:  communityRepo,
		memberRepo:     memberRepo,
		settingsRepo:   settingsRepo,
		followRepo:     followRepo,
		blockRepo:      blockRepo,
		muteRepo:       muteRepo,
		notification:   notification,
		userRepo:       userRepo,
	}
}
