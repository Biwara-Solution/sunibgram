package storage

import (
	"bytes"
	"context"
	"io"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"

	"github.com/aws/aws-sdk-go-v2/aws"
	"github.com/aws/aws-sdk-go-v2/service/s3"
)

type file struct{ *bytes.Reader }

func (file) Close() error { return nil }

func TestStorageOutsideAmazon(t *testing.T) {
	t.Setenv("AWS_ACCESS_KEY_ID", "test")
	t.Setenv("AWS_SECRET_ACCESS_KEY", "test")
	t.Setenv("AWS_PROFILE", "")
	t.Setenv("S3_REGION", "ap-jakarta")
	t.Setenv("S3_BUCKET_MEDIA", "media-1")
	t.Setenv("S3_BUCKET_PRIVATE", "private-1")
	t.Setenv("S3_CDN_BASE_URL", "https://media.example.com")
	t.Setenv("S3_ENDPOINT", "https://cos.ap-jakarta.myqcloud.com")

	st := NewS3Client().(*S3Storage)
	url, err := st.GeneratePresignedURL(context.Background(), "chat/a.jpg", time.Hour)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasPrefix(url, "https://private-1.cos.ap-jakarta.myqcloud.com/chat/a.jpg?") || strings.Contains(strings.ToLower(url), "checksum") {
		t.Errorf("link = %s", url)
	}

	var got *http.Request
	var body []byte
	server := httptest.NewServer(http.HandlerFunc(func(_ http.ResponseWriter, r *http.Request) {
		got = r
		body, _ = io.ReadAll(r.Body)
	}))
	defer server.Close()
	st.client = s3.New(st.client.Options(), func(o *s3.Options) {
		o.BaseEndpoint = aws.String(server.URL)
		o.UsePathStyle = true
	})
	if err := st.Upload(context.Background(), "post/a.jpg", file{bytes.NewReader([]byte("photo"))}, 5, "image/jpeg"); err != nil {
		t.Fatal(err)
	}
	if got.URL.Path != "/media-1/post/a.jpg" || string(body) != "photo" {
		t.Errorf("upload = %s %q", got.URL.Path, body)
	}
	for name := range got.Header {
		if strings.Contains(strings.ToLower(name), "checksum") {
			t.Errorf("a storage outside Amazon refuses the header %s", name)
		}
	}
}

func TestStorageOnAmazon(t *testing.T) {
	var o s3.Options
	withEndpoint("")(&o)
	if o.BaseEndpoint != nil || o.RequestChecksumCalculation != 0 {
		t.Errorf("options changed without S3_ENDPOINT: %v %v", o.BaseEndpoint, o.RequestChecksumCalculation)
	}
}
