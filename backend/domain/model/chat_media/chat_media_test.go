package chatmediamodel_test

import (
	"bytes"
	"testing"

	chatmediamodel "github.com/sunibgram/domain/model/chat_media"
)

type memFile struct{ *bytes.Reader }

func (memFile) Close() error { return nil }

func TestVoiceNoteIsNotAVideo(t *testing.T) {
	webm := []byte("\x1a\x45\xdf\xa3 the same start for sound and film")
	for _, test := range []struct {
		data       []byte
		sent, want string
	}{
		{webm, "audio/webm;codecs=opus", "audio/webm"},
		{webm, "video/webm", "video/webm"},
		{webm, "", "video/webm"},
		{[]byte("\xff\xd8\xff photo"), "audio/webm", "image/jpeg"},
		{[]byte("<script>"), "audio/webm", ""},
	} {
		got, err := chatmediamodel.ValidateChatMediaFile(memFile{bytes.NewReader(test.data)}, test.sent)
		if got != test.want || (err != nil) != (test.want == "") {
			t.Errorf("sent as %q: got %q, %v, want %q", test.sent, got, err, test.want)
		}
	}
}
