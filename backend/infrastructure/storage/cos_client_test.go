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

func TestStorageOnTencent(t *testing.T) {
	t.Setenv("COS_SECRET_ID", "our-id")
	t.Setenv("COS_SECRET_KEY", "test")
	t.Setenv("COS_REGION", "ap-jakarta")
	t.Setenv("COS_BUCKET_MEDIA", "media-1")
	t.Setenv("COS_BUCKET_PRIVATE", "private-1")
	t.Setenv("COS_CDN_BASE_URL", "https://media.example.com")

	st := NewCOSClient(nil).(*COSStorage)
	url, err := st.GeneratePresignedURL(context.Background(), "chat/a.jpg", time.Hour)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasPrefix(url, "https://private-1.cos.ap-jakarta.myqcloud.com/chat/a.jpg?") || !strings.Contains(url, "our-id") || strings.Contains(strings.ToLower(url), "checksum") {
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
			t.Errorf("Tencent refuses the header %s", name)
		}
	}
}

func TestStorageNeedsEverySetting(t *testing.T) {
	names := []string{"COS_REGION", "COS_BUCKET_MEDIA", "COS_BUCKET_PRIVATE", "COS_CDN_BASE_URL", "COS_SECRET_ID", "COS_SECRET_KEY"}
	for _, missing := range names {
		for _, name := range names {
			t.Setenv(name, "x")
		}
		t.Setenv(missing, " ")
		func() {
			defer func() {
				if said := recover(); said != missing+" not set" {
					t.Errorf("without %s: %v", missing, said)
				}
			}()
			NewCOSClient(nil)
		}()
	}
}
