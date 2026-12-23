package mediamodel

import (
	"bytes"
	"image"
	"image/jpeg"
	"testing"
)

func TestImageSize(t *testing.T) {
	var photo bytes.Buffer
	if err := jpeg.Encode(&photo, image.NewGray(image.Rect(0, 0, 640, 480)), nil); err != nil {
		t.Fatal(err)
	}
	webp := func(kind string, rest ...byte) []byte {
		b := append([]byte("RIFF\x00\x00\x00\x00WEBP"+kind+"\x00\x00\x00\x00"), rest...)
		return append(b, make([]byte, 30)...)
	}
	for name, test := range map[string]struct {
		file          []byte
		width, height int
	}{
		"jpeg":          {photo.Bytes(), 640, 480},
		"webp lossy":    {webp("VP8 ", 0, 0, 0, 0x9d, 0x01, 0x2a, 0x80, 0x02, 0xe0, 0x01), 640, 480},
		"webp lossless": {webp("VP8L", 0x2f, 0x7f, 0xc2, 0x77, 0x00), 640, 480},
		"webp extended": {webp("VP8X", 0, 0, 0, 0, 0x7f, 0x02, 0, 0xdf, 0x01, 0), 640, 480},
		"video":         {[]byte("\x00\x00\x00\x18ftypmp42 and more than thirty bytes of film"), 0, 0},
	} {
		r := bytes.NewReader(test.file)
		if w, h := ImageSize(r); w != test.width || h != test.height {
			t.Errorf("%s: got %d x %d, want %d x %d", name, w, h, test.width, test.height)
		}
		if r.Len() != len(test.file) {
			t.Errorf("%s: the file is not back at its start", name)
		}
	}
}
