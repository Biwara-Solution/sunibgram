package storageuc

import (
	"bytes"
	"encoding/binary"
	"io"
	"testing"
	"testing/iotest"
)

func box(name string, content ...[]byte) []byte {
	body := bytes.Join(content, nil)
	return append(append(binary.BigEndian.AppendUint32(nil, uint32(8+len(body))), name...), body...)
}

func TestVideoLosesThePlaceWhereItWasTaken(t *testing.T) {
	place := box("\xa9xyz", []byte("\x00\x12\x15\xc7-6.2018+106.7816/"))
	video := func(udta, meta string) []byte {
		long := append(append([]byte{0, 0, 0, 1}, "mdat"...), 0, 0, 0, 0, 0, 0, 0, 20, 'u', 'd', 't', 'a') // a box with a long length
		return bytes.Join([][]byte{box("ftyp", []byte("qt  ")), long, box("moov", box("mvhd", make([]byte, 100)),
			box("trak", box("tkhd", make([]byte, 84)), box(meta, place)), box(udta, place))}, nil)
	}
	got := func(file []byte, oneByte bool) []byte {
		t.Helper()
		clean, err := withoutPlace(memoryFile{bytes.NewReader(file)}, int64(len(file)))
		if err != nil {
			t.Fatal(err)
		}
		var r io.Reader = clean
		if oneByte {
			r = iotest.OneByteReader(clean)
		}
		out, err := io.ReadAll(r)
		if err != nil {
			t.Fatal(err)
		}
		return out
	}
	for _, oneByte := range []bool{false, true} {
		if out := got(video("udta", "meta"), oneByte); !bytes.Equal(out, video("free", "free")) {
			t.Errorf("one byte at a time %v: the boxes are not only renamed: %q", oneByte, out)
		}
	}
	for _, other := range [][]byte{nil, []byte("GIF89a"), bytes.Repeat([]byte{0xff}, 50), video("free", "free")} {
		if out := got(other, false); !bytes.Equal(out, other) {
			t.Errorf("changed a file without a place: %q", out)
		}
	}
}
