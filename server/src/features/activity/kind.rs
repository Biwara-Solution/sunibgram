#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Like,
    Repost,
    Comment,
    Mention,
    Quote,
    Follow,
    FollowRequest,
    FollowAccepted,
    CommunityRequest,
    CommunityAccepted,
    CommunityEventInvite,
    CommunityEventMention,
    EventReminder,
    EventCancelled,
    EventApproved,
    EventRevision,
    EventDeclined,
    PostRemoved,
}

impl Kind {
    /// The name in the database and in the app.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Like => "like",
            Kind::Repost => "repost",
            Kind::Comment => "comment",
            Kind::Mention => "mention",
            Kind::Quote => "quote",
            Kind::Follow => "follow",
            Kind::FollowRequest => "follow_request",
            Kind::FollowAccepted => "follow_accepted",
            Kind::CommunityRequest => "community_request",
            Kind::CommunityAccepted => "community_accepted",
            Kind::CommunityEventInvite => "community_event_invite",
            Kind::CommunityEventMention => "community_event_mention",
            Kind::EventReminder => "event_reminder",
            Kind::EventCancelled => "event_cancelled",
            Kind::EventApproved => "event_approved",
            Kind::EventRevision => "event_revision",
            Kind::EventDeclined => "event_declined",
            Kind::PostRemoved => "post_removed",
        }
    }
}
