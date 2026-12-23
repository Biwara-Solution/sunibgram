package bootstrap

import (
	"os"

	authuc "github.com/sunibgram/application/usecase/auth"
	bookmarkuc "github.com/sunibgram/application/usecase/bookmark"
	bookmarkcollectionuc "github.com/sunibgram/application/usecase/bookmark_collection"
	cacheuc "github.com/sunibgram/application/usecase/cache"
	categoryuc "github.com/sunibgram/application/usecase/category"
	chatuc "github.com/sunibgram/application/usecase/chat"
	chatmediauc "github.com/sunibgram/application/usecase/chat_media"
	chatreactionuc "github.com/sunibgram/application/usecase/chat_reaction"
	chatroomuc "github.com/sunibgram/application/usecase/chat_room"
	communityuc "github.com/sunibgram/application/usecase/community"
	communityactionconfirmationuc "github.com/sunibgram/application/usecase/community_action_confirmation"
	communityeventuc "github.com/sunibgram/application/usecase/community_event"
	communitypinuc "github.com/sunibgram/application/usecase/community_pin"
	communityrequestuc "github.com/sunibgram/application/usecase/community_request"
	communityruleuc "github.com/sunibgram/application/usecase/community_rule"
	communitythreadpinuc "github.com/sunibgram/application/usecase/community_thread_pin"
	eventuc "github.com/sunibgram/application/usecase/event"
	eventactionconfirmationuc "github.com/sunibgram/application/usecase/event_action_confirmation"
	eventparticipantuc "github.com/sunibgram/application/usecase/event_participant"
	eventpinuc "github.com/sunibgram/application/usecase/event_pin"
	eventthreadpinuc "github.com/sunibgram/application/usecase/event_thread_pin"
	exploreuc "github.com/sunibgram/application/usecase/explore"
	facultyuc "github.com/sunibgram/application/usecase/faculty"
	facultylocationuc "github.com/sunibgram/application/usecase/faculty_location"
	feedbackuc "github.com/sunibgram/application/usecase/feedback"
	feedbackmediauc "github.com/sunibgram/application/usecase/feedback_media"
	followuc "github.com/sunibgram/application/usecase/follow"
	hashtaguc "github.com/sunibgram/application/usecase/hashtag"
	likeuc "github.com/sunibgram/application/usecase/like"
	notificationuc "github.com/sunibgram/application/usecase/notification"
	notificationusermuteuc "github.com/sunibgram/application/usecase/notification_user_mute"
	orderuc "github.com/sunibgram/application/usecase/order"
	premiumsubscriptionuc "github.com/sunibgram/application/usecase/premium_subscription"
	reportuc "github.com/sunibgram/application/usecase/report"
	roleuc "github.com/sunibgram/application/usecase/role"
	schemauc "github.com/sunibgram/application/usecase/schema"
	shareuc "github.com/sunibgram/application/usecase/share"
	threaduc "github.com/sunibgram/application/usecase/thread"
	threadmediauc "github.com/sunibgram/application/usecase/thread_media"
	threadpinuc "github.com/sunibgram/application/usecase/thread_pin"
	threadpolluc "github.com/sunibgram/application/usecase/thread_poll"
	trendreportuc "github.com/sunibgram/application/usecase/trend_report"
	trendingthreaduc "github.com/sunibgram/application/usecase/trending_thread"
	trendinguseruc "github.com/sunibgram/application/usecase/trending_user"
	useruc "github.com/sunibgram/application/usecase/user"
	userblockuc "github.com/sunibgram/application/usecase/user_block"
	userprofileuc "github.com/sunibgram/application/usecase/user_profile"
	usersettingsuc "github.com/sunibgram/application/usecase/user_settings"
	verificationuc "github.com/sunibgram/application/usecase/verification"
	violationuc "github.com/sunibgram/application/usecase/violation"
	authsvciface "github.com/sunibgram/domain/service/auth"
	bookmarksvciface "github.com/sunibgram/domain/service/bookmark"
	bookmarkcollectionsvciface "github.com/sunibgram/domain/service/bookmark_collection"
	cachesvciface "github.com/sunibgram/domain/service/cache"
	categorysvciface "github.com/sunibgram/domain/service/category"
	chatsvciface "github.com/sunibgram/domain/service/chat"
	chatmediasvciface "github.com/sunibgram/domain/service/chat_media"
	chatreactionsvciface "github.com/sunibgram/domain/service/chat_reaction"
	chatroomsvciface "github.com/sunibgram/domain/service/chat_room"
	communitysvciface "github.com/sunibgram/domain/service/community"
	communityactionconfirmationsvciface "github.com/sunibgram/domain/service/community_action_confirmation"
	communityeventsvciface "github.com/sunibgram/domain/service/community_event"
	communitymembersvciface "github.com/sunibgram/domain/service/community_member"
	communitypinsvciface "github.com/sunibgram/domain/service/community_pin"
	communityrequestsvciface "github.com/sunibgram/domain/service/community_request"
	communityrulesvciface "github.com/sunibgram/domain/service/community_rule"
	communitythreadpinsvciface "github.com/sunibgram/domain/service/community_thread_pin"
	eventsvciface "github.com/sunibgram/domain/service/event"
	eventactionconfirmationsvciface "github.com/sunibgram/domain/service/event_action_confirmation"
	eventparticipantsvciface "github.com/sunibgram/domain/service/event_participant"
	eventpinsvciface "github.com/sunibgram/domain/service/event_pin"
	eventthreadpinsvciface "github.com/sunibgram/domain/service/event_thread_pin"
	exploresvciface "github.com/sunibgram/domain/service/explore"
	facultysvciface "github.com/sunibgram/domain/service/faculty"
	facultylocationsvciface "github.com/sunibgram/domain/service/faculty_location"
	feedbacksvciface "github.com/sunibgram/domain/service/feedback"
	feedbackmediasvciface "github.com/sunibgram/domain/service/feedback_media"
	followsvciface "github.com/sunibgram/domain/service/follow"
	hashtagsvciface "github.com/sunibgram/domain/service/hashtag"
	likesvciface "github.com/sunibgram/domain/service/like"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
	notificationusermutesvciface "github.com/sunibgram/domain/service/notification_user_mute"
	ordersvciface "github.com/sunibgram/domain/service/order"
	premiumsubscriptionsvciface "github.com/sunibgram/domain/service/premium_subscription"
	reportsvciface "github.com/sunibgram/domain/service/report"
	rolesvciface "github.com/sunibgram/domain/service/role"
	schemasvciface "github.com/sunibgram/domain/service/schema"
	sharesvciface "github.com/sunibgram/domain/service/share"
	threadsvciface "github.com/sunibgram/domain/service/thread"
	threadmediasvciface "github.com/sunibgram/domain/service/thread_media"
	threadpinsvciface "github.com/sunibgram/domain/service/thread_pin"
	threadpollsvciface "github.com/sunibgram/domain/service/thread_poll"
	trendreportsvciface "github.com/sunibgram/domain/service/trend_report"
	trendingthreadsvciface "github.com/sunibgram/domain/service/trending_thread"
	trendingusersvciface "github.com/sunibgram/domain/service/trending_user"
	usersvciface "github.com/sunibgram/domain/service/user"
	userblocksvciface "github.com/sunibgram/domain/service/user_block"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	usersettingssvciface "github.com/sunibgram/domain/service/user_settings"
	verificationsvciface "github.com/sunibgram/domain/service/verification"
	violationsvciface "github.com/sunibgram/domain/service/violation"
	"github.com/sunibgram/infrastructure/cache"
)

type Services struct {
	Cache                       cachesvciface.ICacheService
	Auth                        authsvciface.IAuthService
	Role                        rolesvciface.IRoleService
	Schema                      schemasvciface.ISchemaService
	User                        usersvciface.IUserService
	UserSettings                usersettingssvciface.IUserSettingsService
	UserProfile                 userprofilesvciface.IUserProfileService
	Verification                verificationsvciface.IVerificationService
	Notification                notificationsvciface.INotificationService
	Follow                      followsvciface.IFollowService
	UserBlock                   userblocksvciface.IUserBlockService
	NotificationUserMute        notificationusermutesvciface.INotificationUserMuteService
	Hashtag                     hashtagsvciface.IHashtagService
	Thread                      threadsvciface.IThreadService
	Event                       eventsvciface.IEventService
	Explore                     exploresvciface.IExploreService
	ThreadMedia                 threadmediasvciface.IThreadMediaService
	Like                        likesvciface.ILikeService
	Bookmark                    bookmarksvciface.IBookmarkService
	BookmarkCollection          bookmarkcollectionsvciface.IBookmarkCollectionService
	ThreadPin                   threadpinsvciface.IThreadPinService
	Category                    categorysvciface.ICategoryService
	Violation                   violationsvciface.IViolationService
	Report                      reportsvciface.IReportService
	Community                   communitysvciface.ICommunityService
	CommunityActionConfirmation communityactionconfirmationsvciface.ICommunityActionConfirmationService
	CommunityEvent              communityeventsvciface.ICommunityEventService
	CommunityMember             communitymembersvciface.ICommunityMemberService
	CommunityRequest            communityrequestsvciface.ICommunityRequestService
	CommunityRule               communityrulesvciface.ICommunityRuleService
	CommunityThreadPin          communitythreadpinsvciface.ICommunityThreadPinService
	CommunityPin                communitypinsvciface.ICommunityPinService
	EventPin                    eventpinsvciface.IEventPinService
	EventParticipant            eventparticipantsvciface.IEventParticipantService
	EventActionConfirmation     eventactionconfirmationsvciface.IEventActionConfirmationService
	Faculty                     facultysvciface.IFacultyService
	FacultyLocation             facultylocationsvciface.IFacultyLocationService
	Feedback                    feedbacksvciface.IFeedbackService
	FeedbackMedia               feedbackmediasvciface.IFeedbackMediaService
	Order                       ordersvciface.IOrderService
	PremiumSubscription         premiumsubscriptionsvciface.IPremiumSubscriptionService
	ChatRoom                    chatroomsvciface.IChatRoomService
	Chat                        chatsvciface.IChatService
	ChatMedia                   chatmediasvciface.IChatMediaService
	ChatReaction                chatreactionsvciface.IChatReactionService
	Share                       sharesvciface.IShareService
	ThreadPoll                  threadpollsvciface.IThreadPollService
	EventThreadPin              eventthreadpinsvciface.IEventThreadPinService
	TrendingUser                trendingusersvciface.ITrendingUserService
	TrendingThread              trendingthreadsvciface.ITrendingThreadService
	TrendReport                 trendreportsvciface.ITrendReportService
}

func NewServices(repos *Repositories, ext *External, c *cache.Cache) *Services {
	profile := userprofileuc.NewUserProfileService(repos.User, repos.Follow, repos.UserBlock, repos.NotificationUserMute, repos.UserProfile, repos.ProfileFieldChange, repos.UserFaculty, repos.FacultyLocation, repos.Cache, ext.Storage)
	notification := notificationuc.NewNotificationService(repos.Notification, repos.User, repos.UserProfile, repos.UserFaculty, ext.Storage, ext.SocketHub, repos.NotificationUserMute)
	follow := followuc.NewFollowService(repos.Follow, repos.User, repos.UserBlock, repos.Cache, notification)
	userBlock := userblockuc.NewUserBlockService(repos.UserBlock, repos.User, repos.Follow)
	notificationUserMute := notificationusermuteuc.NewNotificationUserMuteService(repos.NotificationUserMute, repos.User)
	hashtag := hashtaguc.NewHashtagService(repos.Hashtag, c)
	thread := threaduc.NewThreadService(repos.Thread, repos.Hashtag, repos.Event, repos.EventParticipant, hashtag, repos.Community, repos.CommunityMember, repos.UserSettings, repos.Follow, repos.UserBlock, repos.NotificationUserMute, notification, repos.User)
	like := likeuc.NewLikeService(repos.Like, repos.Thread, repos.Community, repos.CommunityMember, repos.UserSettings, repos.Follow, repos.UserBlock, notification)
	bookmark := bookmarkuc.NewBookmarkService(repos.Bookmark, repos.Thread, repos.Community, repos.CommunityMember, repos.UserSettings, repos.Follow, repos.UserBlock, notification, repos.BookmarkCollection)
	bookmarkCollection := bookmarkcollectionuc.NewBookmarkCollectionService(repos.BookmarkCollection, repos.Bookmark, repos.Thread, repos.UserSettings, repos.Follow)
	communityActionConfirmation := communityactionconfirmationuc.NewCommunityActionConfirmationService(repos.CommunityActionConfirmation)
	eventActionConfirmation := eventactionconfirmationuc.NewEventActionConfirmationService(repos.EventActionConfirmation)
	chatRoom := chatroomuc.NewChatRoomService(repos.ChatRoom, repos.User, repos.UserBlock, ext.Storage)
	chat := chatuc.NewChatService(repos.Chat, repos.ChatRoom, repos.ChatRead, repos.UserBlock, notification)
	share := shareuc.NewShareService(repos.Thread, repos.User, repos.Chat, repos.UserBlock, chat, chatRoom, ext.Storage)

	return &Services{
		Cache:                       cacheuc.NewCacheService(repos.Cache),
		Auth:                        authuc.NewAuthService(repos.User, repos.Role, repos.Verification, repos.UserSettings, ext.Storage, ext.Email, c),
		Role:                        roleuc.NewRoleService(repos.Role),
		Schema:                      schemauc.NewSchemaService(repos.Schema),
		User:                        useruc.NewUserService(repos.User, repos.Follow, repos.UserProfile),
		UserSettings:                usersettingsuc.NewUserSettingsService(repos.UserSettings, repos.Thread),
		UserProfile:                 profile,
		Verification:                verificationuc.NewVerificationService(repos.Verification, repos.User, ext.Email, c),
		Notification:                notification,
		Follow:                      follow,
		UserBlock:                   userBlock,
		NotificationUserMute:        notificationUserMute,
		Hashtag:                     hashtag,
		Thread:                      thread,
		Event:                       eventuc.NewEventService(repos.Event, repos.EventReview, repos.EventPin, repos.EventParticipant, ext.Storage, repos.UserSettings, repos.Follow, repos.Thread, eventActionConfirmation, repos.FacultyLocation),
		Explore:                     exploreuc.NewExploreService(repos.Explore, repos.Thread, repos.UserSettings, repos.Follow),
		ThreadMedia:                 threadmediauc.NewThreadMediaService(repos.Thread, repos.ThreadMedia, ext.Storage),
		Like:                        like,
		Bookmark:                    bookmark,
		BookmarkCollection:          bookmarkCollection,
		ThreadPin:                   threadpinuc.NewThreadPinService(repos.ThreadPin, repos.Thread),
		Category:                    categoryuc.NewCategoryService(repos.Category),
		Violation:                   violationuc.NewViolationService(repos.Violation),
		Report:                      reportuc.NewReportService(repos.Report, repos.Violation, repos.User, repos.Thread, profile, repos.Cache),
		Community:                   communityuc.NewCommunityService(repos.Community, repos.CommunityMember, repos.User, repos.UserProfile, repos.Follow, repos.UserBlock, repos.Category, repos.CommunityRule, repos.CommunityPin, repos.Cache, ext.Storage, communityActionConfirmation),
		CommunityActionConfirmation: communityActionConfirmation,
		CommunityEvent:              communityeventuc.NewCommunityEventService(repos.CommunityEvent, repos.CommunityMember, repos.Community, repos.User, repos.Follow, ext.Storage, notification, repos.UserBlock, repos.NotificationUserMute),
		CommunityMember:             communityuc.NewCommunityMemberService(repos.Community, repos.CommunityMember, repos.Follow, repos.UserBlock, repos.Cache, communityActionConfirmation),
		CommunityRequest:            communityrequestuc.NewCommunityRequestService(repos.Community, repos.CommunityMember, repos.CommunityRequest, repos.UserBlock, repos.Cache),
		CommunityRule:               communityruleuc.NewCommunityRuleService(repos.Community, repos.CommunityRule),
		CommunityThreadPin:          communitythreadpinuc.NewCommunityThreadPinService(repos.CommunityThreadPin, repos.Community, repos.CommunityMember, repos.Thread),
		CommunityPin:                communitypinuc.NewCommunityPinService(repos.CommunityPin, repos.Community, repos.CommunityMember),
		EventPin:                    eventpinuc.NewEventPinService(repos.EventPin, repos.Event),
		EventParticipant:            eventparticipantuc.NewEventParticipantService(repos.EventParticipant, repos.Event, repos.UserBlock),
		Faculty:                     facultyuc.NewFacultyService(repos.Faculty, repos.UserFaculty),
		FacultyLocation:             facultylocationuc.NewFacultyLocationService(repos.FacultyLocation),
		Feedback:                    feedbackuc.NewFeedbackService(repos.Feedback),
		FeedbackMedia:               feedbackmediauc.NewFeedbackMediaService(repos.FeedbackMedia, ext.Storage),
		Order:                       orderuc.NewOrderService(repos.Order, repos.User, repos.PremiumSubscription, repos.Community, repos.Cache, os.Getenv("MIDTRANS_SERVER_KEY"), os.Getenv("MIDTRANS_ENV")),
		PremiumSubscription:         premiumsubscriptionuc.NewPremiumSubscriptionService(repos.User, repos.PremiumSubscription, repos.Community, repos.Cache),
		ChatRoom:                    chatRoom,
		Chat:                        chat,
		ChatMedia:                   chatmediauc.NewChatMediaService(repos.Chat, repos.ChatMedia, ext.Storage),
		ChatReaction:                chatreactionuc.NewChatReactionService(repos.Chat, repos.ChatReaction, repos.ChatRoom, repos.UserBlock),
		Share:                       share,
		ThreadPoll:                  threadpolluc.NewThreadPollService(repos.Thread, repos.ThreadPoll, repos.UserBlock, ext.Storage),
		EventThreadPin:              eventthreadpinuc.NewEventThreadPinService(repos.EventThreadPin, repos.Event, repos.Thread),
		TrendingUser:                trendinguseruc.NewTrendingUserService(repos.TrendingUser, repos.TrendingUserSnapshot, repos.Follow),
		TrendingThread:              trendingthreaduc.NewTrendingThreadService(repos.TrendingThread),
		TrendReport:                 trendreportuc.NewTrendReportService(repos.TrendReport, hashtag),
	}
}
