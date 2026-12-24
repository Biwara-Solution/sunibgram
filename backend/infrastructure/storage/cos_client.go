package storage

import (
	"context"
	"fmt"
	"mime/multipart"
	"os"
	"strings"
	"sync"
	"time"

	"github.com/aws/aws-sdk-go-v2/aws"
	"github.com/aws/aws-sdk-go-v2/credentials"
	"github.com/aws/aws-sdk-go-v2/service/s3"

	storagesvciface "github.com/sunibgram/domain/service/storage"
)

type presignedEntry struct {
	url     string
	expires time.Time
}

const presignSafetyMargin = 5 * time.Minute

const (
	// A call that hangs must not keep a request or a timed job busy for ever.
	uploadTimeout = 2 * time.Minute
	deleteTimeout = 15 * time.Second
	// The name of a file never changes, so a browser can keep it. Not longer than a week, so a
	// deleted photo does not stay in a CDN for long.
	fileCacheControl = "max-age=604800, immutable"
)

// COSStorage keeps files on Tencent COS. It speaks the S3 protocol, so the Go library for S3 is used.
// Two buckets: media (public, at COS_CDN_BASE_URL) and private (presigned only).
// The bucket for any operation is derived from the object key's top-level prefix.
type COSStorage struct {
	client        *s3.Client
	presigner     *s3.PresignClient
	mediaBucket   string
	privateBucket string
	cdnBaseURL    string
	presignMu     sync.RWMutex
	presignCache  map[string]presignedEntry
	presignSwept  time.Time
}

// Object key prefixes that route to the private bucket. Everything else → media.
var privatePrefixes = map[string]struct{}{
	"chat":           {},
	"document-event": {},
}

func NewCOSClient() storagesvciface.IStorageService {
	mediaBucket, privateBucket := setting("COS_BUCKET_MEDIA"), setting("COS_BUCKET_PRIVATE")
	region := setting("COS_REGION")
	client := s3.New(s3.Options{
		Region:       region,
		BaseEndpoint: aws.String("https://cos." + region + ".myqcloud.com"),
		Credentials:  credentials.NewStaticCredentialsProvider(setting("COS_SECRET_ID"), setting("COS_SECRET_KEY"), ""),
		// Tencent refuses the checksums that the SDK adds by default.
		RequestChecksumCalculation: aws.RequestChecksumCalculationWhenRequired,
		ResponseChecksumValidation: aws.ResponseChecksumValidationWhenRequired,
	})
	return &COSStorage{
		client:        client,
		presigner:     s3.NewPresignClient(client),
		mediaBucket:   mediaBucket,
		privateBucket: privateBucket,
		cdnBaseURL:    strings.TrimRight(setting("COS_CDN_BASE_URL"), "/"),
		presignCache:  make(map[string]presignedEntry),
	}
}

func setting(name string) string {
	value := strings.TrimSpace(os.Getenv(name))
	if value == "" {
		panic(name + " not set")
	}
	return value
}

func (s *COSStorage) bucketFor(objectName string) string {
	idx := strings.Index(objectName, "/")
	if idx <= 0 {
		return s.mediaBucket
	}
	if _, ok := privatePrefixes[objectName[:idx]]; ok {
		return s.privateBucket
	}
	return s.mediaBucket
}

func (s *COSStorage) Upload(ctx context.Context, objectName string, file multipart.File, size int64, contentType string) error {
	ctx, cancel := context.WithTimeout(ctx, uploadTimeout)
	defer cancel()
	_, err := s.client.PutObject(ctx, &s3.PutObjectInput{
		Bucket:        aws.String(s.bucketFor(objectName)),
		Key:           aws.String(objectName),
		Body:          file,
		ContentLength: aws.Int64(size),
		ContentType:   aws.String(contentType),
		CacheControl:  aws.String(fileCacheControl),
	})
	if err != nil {
		return fmt.Errorf("upload failed: %w", err)
	}
	return nil
}

func (s *COSStorage) GetURL(objectName string) string {
	return fmt.Sprintf("%s/%s", s.cdnBaseURL, objectName)
}

func (s *COSStorage) Delete(ctx context.Context, objectName string) error {
	ctx, cancel := context.WithTimeout(ctx, deleteTimeout)
	defer cancel()
	_, err := s.client.DeleteObject(ctx, &s3.DeleteObjectInput{
		Bucket: aws.String(s.bucketFor(objectName)),
		Key:    aws.String(objectName),
	})
	if err != nil {
		return fmt.Errorf("delete failed: %w", err)
	}
	return nil
}

func (s *COSStorage) GeneratePresignedURL(ctx context.Context, objectName string, expires time.Duration) (string, error) {
	now := time.Now()
	cacheKey := fmt.Sprintf("%s|%d", objectName, int64(expires))
	s.presignMu.RLock()
	if entry, ok := s.presignCache[cacheKey]; ok && entry.expires.After(now) {
		s.presignMu.RUnlock()
		return entry.url, nil
	}
	s.presignMu.RUnlock()

	req, err := s.presigner.PresignGetObject(ctx, &s3.GetObjectInput{
		Bucket: aws.String(s.bucketFor(objectName)),
		Key:    aws.String(objectName),
	}, s3.WithPresignExpires(expires))
	if err != nil {
		return "", fmt.Errorf("presign failed: %w", err)
	}

	s.presignMu.Lock()
	// Once a minute, because everyone who opens a photo waits here.
	if now.Sub(s.presignSwept) > time.Minute {
		s.presignSwept = now
		for k, v := range s.presignCache {
			if !v.expires.After(now) {
				delete(s.presignCache, k)
			}
		}
	}
	s.presignCache[cacheKey] = presignedEntry{url: req.URL, expires: now.Add(expires - presignSafetyMargin)}
	s.presignMu.Unlock()
	return req.URL, nil
}
