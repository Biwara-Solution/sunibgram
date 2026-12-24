package storageuc_test

import (
	"bytes"
	"context"
	"errors"
	"image"
	"image/color"
	"image/jpeg"
	"image/png"
	"mime/multipart"
	"sort"
	"strings"
	"sync"
	"testing"

	storageuc "github.com/sunibgram/application/usecase/storage"
	storagesvciface "github.com/sunibgram/domain/service/storage"
)

type memory struct {
	storagesvciface.IStorageService
	mu    sync.Mutex
	files map[string][]byte
	types map[string]string
	fails string
}

func (m *memory) Upload(_ context.Context, name string, file multipart.File, size int64, contentType string) error {
	if m.fails != "" && strings.HasSuffix(name, m.fails) {
		return errors.New("storage is away")
	}
	b := make([]byte, size)
	if _, err := file.ReadAt(b, 0); err != nil {
		return err
	}
	m.mu.Lock()
	defer m.mu.Unlock()
	m.files[name] = b
	if m.types != nil {
		m.types[name] = contentType
	}
	return nil
}

func (m *memory) Delete(_ context.Context, name string) error {
	m.mu.Lock()
	defer m.mu.Unlock()
	delete(m.files, name)
	return nil
}

// webpWithTwoSizes says 1000x1000 in its header, and the picture inside is 4000x4000. With 16384x16384
// inside, 54 bytes took 1 GB of memory.
var webpWithTwoSizes = []byte("RIFF\x2c\x00\x00\x00WEBPVP8X\x0a\x00\x00\x00\x00\x00\x00\x00\xe7\x03\x00\xe7\x03\x00" +
	"VP8L\x0e\x00\x00\x00\x2f\x9f\xcf\xe7\x03\x88\x88\xfe\x07\x00\x00\x00\x00\x00")

func TestSmallCopies(t *testing.T) {
	ctx := context.Background()
	picture := func(width, height int, c color.Color, encode func(*bytes.Buffer, image.Image) error) []byte {
		t.Helper()
		img := image.NewNRGBA(image.Rect(0, 0, width, height))
		for i := range width * height {
			img.Set(i%width, i/width, c)
		}
		var b bytes.Buffer
		if err := encode(&b, img); err != nil {
			t.Fatal(err)
		}
		return b.Bytes()
	}
	asJPEG := func(b *bytes.Buffer, i image.Image) error { return jpeg.Encode(b, i, nil) }
	asPNG := func(b *bytes.Buffer, i image.Image) error { return png.Encode(b, i) }
	blue := color.NRGBA{20, 60, 200, 255}
	photo := picture(1200, 900, blue, asJPEG)
	turned := append(append([]byte{0xff, 0xd8, 0xff, 0xe1, 0, 8}, "Exif\x00\x00"...), photo[2:]...)

	upload := func(store *memory, prefix, filename string, content []byte) (string, error) {
		t.Helper()
		var body bytes.Buffer
		w := multipart.NewWriter(&body)
		part, _ := w.CreateFormFile("files", filename)
		part.Write(content)
		w.Close()
		form, err := multipart.NewReader(&body, w.Boundary()).ReadForm(1 << 20)
		if err != nil {
			t.Fatal(err)
		}
		header := form.File["files"][0]
		file, err := header.Open()
		if err != nil {
			t.Fatal(err)
		}
		return storageuc.NewStorageUsecase(store).Upload(ctx, prefix, file, header)
	}

	for _, c := range []struct {
		what, prefix, file string
		content            []byte
		mark               string
		sizes              []string
	}{
		{"photo", "post", "a.jpg", photo, "-w320-640-1080.jpg", []string{"1080x810", "320x240", "640x480"}},
		{"avatar", "avatar", "a.jpg", photo, "-w128-320.jpg", []string{"128x96", "320x240"}},
		{"small photo", "post", "a.png", picture(400, 100, blue, asPNG), "-w320.png", []string{"320x80"}},
		{"very wide photo", "post", "a.png", picture(2000, 2, blue, asPNG), "-w320-640-1080.png", []string{"1080x1", "320x1", "640x1"}},
		{"tiny photo", "post", "a.png", picture(300, 300, blue, asPNG), ".png", nil},
		{"see-through picture", "post", "a.png", picture(1200, 900, color.NRGBA{20, 60, 200, 90}, asPNG), ".png", nil},
		{"turned photo", "post", "a.jpg", turned, ".jpg", nil},
		{"video", "post", "a.mp4", []byte("\x00\x00\x00\x18ftypmp42"), ".mp4", nil},
		{"photo in a message", "chat", "a.jpg", photo, "-w640.jpg", []string{"640x480"}},
		{"damaged photo", "post", "a.jpg", photo[:700], ".jpg", nil},
		{"photo larger than it says", "post", "a.webp", webpWithTwoSizes, ".webp", nil},
	} {
		store := &memory{files: map[string][]byte{}}
		name, err := upload(store, c.prefix, c.file, c.content)
		if err != nil {
			t.Fatalf("%s: %v", c.what, err)
		}
		// "post/" and a uuid of 36 characters come before the mark.
		if mark := name[len(c.prefix)+1+36:]; mark != c.mark {
			t.Errorf("%s: name ends with %q, want %q", c.what, mark, c.mark)
		}
		if !bytes.Equal(store.files[name], c.content) {
			t.Errorf("%s: the full file changed", c.what)
		}
		var sizes []string
		for other, b := range store.files {
			if other == name {
				continue
			}
			small, _, err := image.Decode(bytes.NewReader(b))
			if err != nil {
				t.Fatalf("%s: %s: %v", c.what, other, err)
			}
			if _, _, b, _ := small.At(1, 0).RGBA(); b>>8 < 180 {
				t.Errorf("%s: %s lost its colour", c.what, other)
			}
			sizes = append(sizes, strings.ReplaceAll(strings.Trim(small.Bounds().Max.String(), "()"), ",", "x"))
		}
		sort.Strings(sizes)
		if strings.Join(sizes, " ") != strings.Join(c.sizes, " ") {
			t.Errorf("%s: copies %v, want %v", c.what, sizes, c.sizes)
		}
		if err := storageuc.NewStorageUsecase(store).Delete(ctx, name); err != nil || len(store.files) != 0 {
			t.Errorf("%s: %d files stayed after deleting (%v)", c.what, len(store.files), err)
		}
	}

	store := &memory{files: map[string][]byte{}, fails: "_640.jpg"}
	if _, err := upload(store, "post", "a.jpg", photo); err == nil || len(store.files) != 0 {
		t.Errorf("a failed upload left %d files (%v)", len(store.files), err)
	}
}

func BenchmarkSmallCopies(b *testing.B) {
	var file bytes.Buffer
	if err := jpeg.Encode(&file, image.NewRGBA(image.Rect(0, 0, 1920, 1440)), nil); err != nil {
		b.Fatal(err)
	}
	var body bytes.Buffer
	w := multipart.NewWriter(&body)
	part, _ := w.CreateFormFile("files", "a.jpg")
	part.Write(file.Bytes())
	w.Close()
	form, err := multipart.NewReader(&body, w.Boundary()).ReadForm(8 << 20)
	if err != nil {
		b.Fatal(err)
	}
	service := storageuc.NewStorageUsecase(&memory{files: map[string][]byte{}})
	for b.Loop() {
		f, _ := form.File["files"][0].Open()
		if _, err := service.Upload(context.Background(), "post", f, form.File["files"][0]); err != nil {
			b.Fatal(err)
		}
	}
}

func TestFileTypeIsNotWhatTheSenderWrote(t *testing.T) {
	for filename, want := range map[string]string{"a.GIF": "image/gif", "a.pdf": "application/pdf", "a.html": "application/octet-stream"} {
		store := &memory{files: map[string][]byte{}, types: map[string]string{}}
		content := []byte("GIF89a<script>")
		header := &multipart.FileHeader{Filename: filename, Size: int64(len(content)), Header: map[string][]string{"Content-Type": {"text/html"}}}
		name, err := storageuc.NewStorageUsecase(store).Upload(context.Background(), "chat", testFile{bytes.NewReader(content)}, header)
		if err != nil || store.types[name] != want {
			t.Errorf("%s is stored as %q (%v), want %q", filename, store.types[name], err, want)
		}
	}
}

type testFile struct{ *bytes.Reader }

func (testFile) Close() error { return nil }
