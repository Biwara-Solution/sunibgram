package storageuc

import (
	"bytes"
	"context"
	"fmt"
	"mime/multipart"
	"path/filepath"
	"strconv"
	"strings"
	"time"

	"github.com/google/uuid"
	"golang.org/x/sync/errgroup"

	storagesvciface "github.com/sunibgram/domain/service/storage"
)

// Two-bucket model. Bucket name = "media" (public) or "private"
// (presigned). Object key = "<prefix>/<uuid>.<ext>". Both bucket+prefix are
// derived from upload type; bucket no longer leaks into the DB.
type bucketPrefix struct {
	Bucket string
	Prefix string
}

const (
	bucketMedia   = "media"
	bucketPrivate = "private"
)

var bucketPrefixMap = map[string]bucketPrefix{
	"avatar":                 {bucketMedia, "avatar"},
	"banner":                 {bucketMedia, "banner"},
	"post":                   {bucketMedia, "post"},
	"poll":                   {bucketMedia, "poll"},
	"community_banner":       {bucketMedia, "community-banner"},
	"community_event_banner": {bucketMedia, "community-event-banner"},
	"event_banner":           {bucketMedia, "event-banner"},
	"group_avatar":           {bucketMedia, "group-avatar"},
	"chat":                   {bucketPrivate, "chat"},
	"document_event":         {bucketPrivate, "document-event"},
}

// contentTypes is what the browser is told a file is. What the sender wrote is not used: a page
// stored as "text/html" would run on the address of the photos.
var contentTypes = map[string]string{
	".jpg": "image/jpeg", ".jpeg": "image/jpeg", ".png": "image/png", ".webp": "image/webp", ".gif": "image/gif",
	".mp4": "video/mp4", ".mov": "video/quicktime", ".avi": "video/x-msvideo", ".mkv": "video/x-matroska", ".webm": "video/webm",
	".mp3": "audio/mpeg", ".m4a": "audio/mp4", ".ogg": "audio/ogg", ".wav": "audio/wav",
	".pdf": "application/pdf", ".doc": "application/msword",
	".docx": "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
}

type StorageUsecase struct {
	storage storagesvciface.IStorageService
}

func NewStorageUsecase(storage storagesvciface.IStorageService) *StorageUsecase {
	return &StorageUsecase{storage: storage}
}

// ResolveBucketAndPrefix returns the logical bucket name ("media" or "private")
// and the key prefix for the given upload type.
func (s *StorageUsecase) ResolveBucketAndPrefix(uploadType string) (string, string, error) {
	bp, ok := bucketPrefixMap[strings.ToLower(uploadType)]
	if !ok {
		return "", "", fmt.Errorf("upload type '%s' is not allowed", uploadType)
	}
	return bp.Bucket, bp.Prefix, nil
}

func (s *StorageUsecase) Upload(ctx context.Context, prefix string, file multipart.File, header *multipart.FileHeader) (string, error) {
	copies, err := smallCopies(prefix, file)
	if err != nil {
		return "", err
	}
	ext := strings.ToLower(filepath.Ext(header.Filename))
	objectName := fmt.Sprintf("%s/%s%s%s", prefix, uuid.New().String(), copiesMark(prefix, copies), ext)

	if ext == ".mp4" || ext == ".mov" {
		if file, err = withoutPlace(file, header.Size); err != nil {
			return "", err
		}
	}

	contentType := contentTypes[ext]
	if contentType == "" {
		contentType = "application/octet-stream"
	}

	var g errgroup.Group
	g.Go(func() error { return s.storage.Upload(ctx, objectName, file, header.Size, contentType) })
	for width, small := range copies {
		g.Go(func() error {
			return s.storage.Upload(ctx, copyName(objectName, strconv.Itoa(width)), memoryFile{bytes.NewReader(small)}, int64(len(small)), "image/jpeg")
		})
	}
	if err := g.Wait(); err != nil {
		if len(copies) > 0 {
			_ = s.Delete(context.WithoutCancel(ctx), objectName)
		}
		return "", err
	}
	return objectName, nil
}

func (s *StorageUsecase) GetURL(objectName string) string {
	return s.storage.GetURL(objectName)
}

func (s *StorageUsecase) Delete(ctx context.Context, objectName string) error {
	for _, name := range copyNames(objectName) {
		if err := s.storage.Delete(ctx, name); err != nil {
			return err
		}
	}
	return s.storage.Delete(ctx, objectName)
}

func (s *StorageUsecase) GeneratePresignedURL(ctx context.Context, objectName string) (string, error) {
	return s.storage.GeneratePresignedURL(ctx, objectName, 24*time.Hour)
}
