package storageuc

import (
	"encoding/binary"
	"io"
	"mime/multipart"
)

// placeFree is a video without the notes a phone writes into it, such as the place where it was
// taken. The boxes that hold them keep their size and are renamed to "free", which players skip.
type placeFree struct {
	multipart.File
	names []int64 // where the name of each such box starts
}

// withoutPlace finds those boxes in an MP4 or MOV file. Another kind of file stays as it is.
func withoutPlace(file multipart.File, size int64) (multipart.File, error) {
	defer file.Seek(0, io.SeekStart)
	var names []int64
	var walk func(from, to int64, depth int) error
	walk = func(from, to int64, depth int) error {
		for from+8 <= to {
			var head [16]byte
			n, err := file.ReadAt(head[:], from)
			if err != nil && (err != io.EOF || n < 8) {
				return err
			}
			length, start := int64(binary.BigEndian.Uint32(head[:4])), int64(8)
			switch {
			case length == 0:
				length = to - from
			case length == 1 && n == 16:
				length, start = int64(binary.BigEndian.Uint64(head[8:])), 16
			}
			if length < start || length > to-from {
				return nil // damaged, or not a video
			}
			switch string(head[4:8]) {
			case "udta", "meta", "uuid":
				names = append(names, from+4)
			case "moov", "trak":
				if depth < 2 {
					if err := walk(from+start, from+length, depth+1); err != nil {
						return err
					}
				}
			}
			from += length
		}
		return nil
	}
	if err := walk(0, size, 0); err != nil {
		return nil, err
	}
	if len(names) == 0 {
		return file, nil
	}
	return &placeFree{file, names}, nil
}

func (f *placeFree) Read(p []byte) (int, error) {
	at, err := f.File.Seek(0, io.SeekCurrent)
	if err != nil {
		return 0, err
	}
	n, err := f.File.Read(p)
	f.rename(p[:n], at)
	return n, err
}

func (f *placeFree) ReadAt(p []byte, at int64) (int, error) {
	n, err := f.File.ReadAt(p, at)
	f.rename(p[:n], at)
	return n, err
}

func (f *placeFree) rename(p []byte, at int64) {
	for _, name := range f.names {
		for i := range int64(4) {
			if place := name + i - at; place >= 0 && place < int64(len(p)) {
				p[place] = "free"[i]
			}
		}
	}
}
