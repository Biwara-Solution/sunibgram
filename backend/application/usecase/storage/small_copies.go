package storageuc

import (
	"bytes"
	"image"
	"image/jpeg"
	_ "image/png"
	"io"
	"mime/multipart"
	"path"
	"regexp"
	"slices"
	"strconv"
	"strings"

	"golang.org/x/image/draw"
	_ "golang.org/x/image/webp"
)

// Widths of the copies that the lists load instead of the full photo. The name of the photo says
// which copies exist: "post/<uuid>-w320-640.jpg" has "post/<uuid>-w320-640_320.jpg" and "..._640.jpg".
// frontend/lib/photo.ts reads the same names.
var copyWidths = map[string][]int{
	"avatar":                 {128, 320},
	"group-avatar":           {128, 320},
	"poll":                   {128, 320},
	"post":                   {320, 640, 1080},
	"chat":                   {640},
	"community-banner":       {640, 1080},
	"community-event-banner": {640, 1080},
	"event-banner":           {640, 1080},
}

// The app sends at most 1920 px. A larger photo is kept without copies, because opening it takes
// a lot of memory: 25 million pixels are about 100 MB.
const maxPixels = 25_000_000

// Photos that are made smaller at the same time.
var resizing = make(chan struct{}, 4)

type memoryFile struct{ *bytes.Reader }

func (memoryFile) Close() error { return nil }

// smallCopies makes the copies of a photo. It makes none of a video, a picture with see-through
// parts (JPEG would paint them black) or a photo that is stored turned, because the copy loses the turn.
func smallCopies(prefix string, file multipart.File) (map[int][]byte, error) {
	defer file.Seek(0, io.SeekStart)
	widths := copyWidths[prefix]
	if len(widths) == 0 {
		return nil, nil
	}
	start := make([]byte, 64<<10)
	n, err := io.ReadFull(file, start)
	if err != nil && err != io.ErrUnexpectedEOF && err != io.EOF {
		return nil, err
	}
	config, _, err := image.DecodeConfig(bytes.NewReader(start[:n]))
	if err != nil || config.Width <= widths[0] || config.Width*config.Height > maxPixels || bytes.Contains(start[:n], []byte("Exif\x00\x00")) {
		return nil, nil
	}
	if _, err := file.Seek(0, io.SeekStart); err != nil {
		return nil, err
	}

	resizing <- struct{}{}
	defer func() { <-resizing }()
	photo, _, err := image.Decode(file)
	if err != nil {
		return nil, nil // a damaged file: the full photo is stored as it is
	}
	if o, ok := photo.(interface{ Opaque() bool }); ok && !o.Opaque() {
		return nil, nil
	}
	copies := map[int][]byte{}
	// From wide to narrow, each from the one before: that takes half the time.
	for _, width := range slices.Backward(widths) {
		if width >= config.Width {
			continue
		}
		small := image.NewRGBA(image.Rect(0, 0, width, max(1, config.Height*width/config.Width)))
		draw.BiLinear.Scale(small, small.Bounds(), photo, photo.Bounds(), draw.Src, nil)
		var out bytes.Buffer
		if err := jpeg.Encode(&out, small, &jpeg.Options{Quality: 80}); err != nil {
			return nil, err
		}
		copies[width], photo = out.Bytes(), small
	}
	return copies, nil
}

var withCopies = regexp.MustCompile(`-w(\d+(?:-\d+)*)\.\w+$`)

// copyNames has the names of the copies of a stored photo.
func copyNames(objectName string) []string {
	match := withCopies.FindStringSubmatch(objectName)
	if match == nil {
		return nil
	}
	var names []string
	for _, width := range strings.Split(match[1], "-") {
		names = append(names, copyName(objectName, width))
	}
	return names
}

// SmallCopy is the name of the smallest copy of a stored photo, or of the photo when it has none.
func (s *StorageUsecase) SmallCopy(objectName string) string {
	if names := copyNames(objectName); len(names) > 0 {
		return names[0]
	}
	return objectName
}

func copyName(objectName, width string) string {
	return strings.TrimSuffix(objectName, path.Ext(objectName)) + "_" + width + ".jpg"
}

// copiesMark is the part of the name that lists the copies.
func copiesMark(prefix string, copies map[int][]byte) string {
	mark := ""
	for _, width := range copyWidths[prefix] {
		if copies[width] != nil {
			mark += "-" + strconv.Itoa(width)
		}
	}
	if mark != "" {
		mark = "-w" + mark[1:]
	}
	return mark
}
