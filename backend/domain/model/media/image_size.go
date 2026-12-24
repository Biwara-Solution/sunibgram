package mediamodel

import (
	"encoding/binary"
	"image"
	_ "image/gif"
	_ "image/jpeg"
	_ "image/png"
	"io"
)

// ImageSize reads the width and height from the start of a photo. It returns 0, 0 for a video or
// a file it cannot read, and puts the file back at its start.
func ImageSize(file io.ReadSeeker) (width, height int) {
	defer file.Seek(0, io.SeekStart)
	if config, _, err := image.DecodeConfig(file); err == nil {
		return config.Width, config.Height
	}
	if _, err := file.Seek(0, io.SeekStart); err != nil {
		return 0, 0
	}
	return webpSize(file)
}

// The standard library cannot read WebP. Its header has three forms:
// https://developers.google.com/speed/webp/docs/riff_container
func webpSize(file io.Reader) (width, height int) {
	var b [30]byte
	if _, err := io.ReadFull(file, b[:]); err != nil || string(b[:4]) != "RIFF" || string(b[8:12]) != "WEBP" {
		return 0, 0
	}
	switch string(b[12:16]) {
	case "VP8 ":
		return int(binary.LittleEndian.Uint16(b[26:]) & 0x3fff), int(binary.LittleEndian.Uint16(b[28:]) & 0x3fff)
	case "VP8L":
		bits := binary.LittleEndian.Uint32(b[21:])
		return int(bits&0x3fff) + 1, int(bits>>14&0x3fff) + 1
	case "VP8X":
		return (int(b[24]) | int(b[25])<<8 | int(b[26])<<16) + 1, (int(b[27]) | int(b[28])<<8 | int(b[29])<<16) + 1
	}
	return 0, 0
}
