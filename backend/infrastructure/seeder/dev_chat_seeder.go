package seeder

import (
	"log"
	"strings"
	"time"

	"gorm.io/gorm"

	chatmodel "github.com/sunibgram/domain/model/chat"
	chatroommodel "github.com/sunibgram/domain/model/chat_room"
	chatroommembermodel "github.com/sunibgram/domain/model/chat_room_member"
	usermodel "github.com/sunibgram/domain/model/user"
)

type demoChatMessage struct {
	Sender string
	Text   string
}

type demoChatRoom struct {
	Name     string // "" for private (1:1)
	Type     chatroommodel.ChatRoomType
	Members  []string
	Messages []demoChatMessage
}

var demoChatRooms = []demoChatRoom{
	{
		Type:    chatroommodel.ChatRoomTypePrivate,
		Members: []string{"devin.hi", "Octa.hi"},
		Messages: []demoChatMessage{
			{"devin.hi", "yo are you going to the bootcamp saturday?"},
			{"Octa.hi", "I'm literally running it lol"},
			{"devin.hi", "oh. right. see you there then 😭"},
			{"Octa.hi", "save me a seat in the front"},
		},
	},
	{
		Name: "BNCC Core Team", Type: chatroommodel.ChatRoomTypeGroup,
		Members: []string{"Octa.hi", "irfan.hi", "hana.hi", "devin.hi"},
		Messages: []demoChatMessage{
			{"Octa.hi", "ok team, bootcamp prep checklist in the doc"},
			{"hana.hi", "slides are 80% done, will finish tonight"},
			{"irfan.hi", "backend demo repo is ready 👍"},
			{"devin.hi", "I'll handle registration desk"},
			{"Octa.hi", "legends. let's gooo"},
		},
	},
	{
		Name: "Photo Walk Squad", Type: chatroommodel.ChatRoomTypeGroup,
		Members: []string{"gilang.hi", "dina.hi", "chermiese", "hana.hi"},
		Messages: []demoChatMessage{
			{"gilang.hi", "meet at anggrek lobby 6pm sharp"},
			{"dina.hi", "bringing my tripod finally"},
			{"chermiese", "can someone lend me a 50mm 🥺"},
			{"hana.hi", "I got you chermiese"},
		},
	},
}

func seedDevChats(db *gorm.DB, users map[string]usermodel.User) {
	for _, room := range demoChatRooms {
		members := make([]usermodel.User, 0, len(room.Members))
		for _, m := range room.Members {
			if u, ok := users[m]; ok {
				members = append(members, u)
			}
		}
		if len(members) < 2 {
			continue
		}

		// Running it again adds nothing: groups match by name, private rooms by their two people.
		pair := chatroommodel.PairKey(members[0].UserID, members[1].UserID)
		same := db.Where("pair_key = ?", pair)
		if room.Type == chatroommodel.ChatRoomTypeGroup {
			same = db.Where("name = ? AND type = ?", room.Name, room.Type)
		}
		if err := same.First(&chatroommodel.ChatRoom{}).Error; err == nil {
			continue
		}

		cr := chatroommodel.ChatRoom{
			Type:        room.Type,
			MemberCount: len(members),
			CreatedAt:   time.Now().Add(-24 * time.Hour),
		}
		if room.Name != "" {
			name := room.Name
			cr.Name = &name
		} else {
			cr.PairKey = &pair
		}
		if err := db.Create(&cr).Error; err != nil {
			log.Printf("dev seeder: chat room failed: %v", err)
			continue
		}

		for _, m := range members {
			db.Create(&chatroommembermodel.ChatRoomMember{
				RoomID:   cr.RoomID,
				UserID:   m.UserID,
				JoinedAt: time.Now().Add(-24 * time.Hour),
			})
		}

		base := time.Now().Add(-3 * time.Hour)
		for i, msg := range room.Messages {
			sender, ok := users[msg.Sender]
			if !ok {
				continue
			}
			text := msg.Text
			chat := chatmodel.Chat{
				RoomID:    cr.RoomID,
				SenderID:  sender.UserID,
				Message:   &text,
				CreatedAt: base.Add(time.Duration(i) * 2 * time.Minute),
			}
			db.Create(&chat)
			db.Model(&chatroommembermodel.ChatRoomMember{}).Where("room_id = ?", cr.RoomID).
				UpdateColumn("last_read_chat_id", chat.ChatID)
		}
		label := room.Name
		if label == "" {
			label = "private"
		}
		log.Printf("dev seeder: chat room %q created (%d members, %d messages)", label, len(members), len(room.Messages))
	}
}

// uuidSlug builds a short, deterministic, filename-safe slug from arbitrary text
// for placeholder object names.
func uuidSlug(s string) string {
	s = strings.ToLower(strings.TrimSpace(s))
	var b strings.Builder
	for _, r := range s {
		switch {
		case r >= 'a' && r <= 'z', r >= '0' && r <= '9':
			b.WriteRune(r)
		case r == ' ' || r == '-' || r == '_':
			b.WriteRune('-')
		}
	}
	out := b.String()
	if len(out) > 40 {
		out = out[:40]
	}
	return strings.Trim(out, "-")
}
