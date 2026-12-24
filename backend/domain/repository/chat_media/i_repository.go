package chatmediarepoiface

import chatmediamodel "github.com/sunibgram/domain/model/chat_media"

type IChatMediaRepository interface {
	FindByChatIDs(chatIDs []uint) ([]chatmediamodel.ChatMedia, error)
}
