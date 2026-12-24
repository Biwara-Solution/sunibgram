package chatmediauc

import (
	"context"
	"log"
	"mime/multipart"
	"sync"

	storageuc "github.com/sunibgram/application/usecase/storage"
	chatmediamodel "github.com/sunibgram/domain/model/chat_media"
	mediamodel "github.com/sunibgram/domain/model/media"
	chatmediarepoiface "github.com/sunibgram/domain/repository/chat_media"
	chatmediasvciface "github.com/sunibgram/domain/service/chat_media"
)

type ChatMediaService struct {
	mediaRepo chatmediarepoiface.IChatMediaRepository
	storage   *storageuc.StorageUsecase
}

func NewChatMediaService(mediaRepo chatmediarepoiface.IChatMediaRepository, storage *storageuc.StorageUsecase) chatmediasvciface.IChatMediaService {
	return &ChatMediaService{mediaRepo: mediaRepo, storage: storage}
}

func (s *ChatMediaService) Upload(ctx context.Context, files []*multipart.FileHeader) ([]chatmediamodel.ChatMedia, error) {
	if err := chatmediamodel.ValidateChatMediaCount(len(files)); err != nil {
		return nil, err
	}
	_, prefix, err := s.storage.ResolveBucketAndPrefix("chat")
	if err != nil {
		return nil, err
	}

	for _, header := range files {
		if err := mediamodel.ValidateUploadSize(header, mediamodel.MaxChatMediaUploadSize); err != nil {
			return nil, err
		}
		if err := chatmediamodel.ValidateChatMediaExt(header.Filename); err != nil {
			return nil, err
		}
	}

	media, err := s.uploadFiles(ctx, prefix, files)
	if err != nil {
		s.Drop(ctx, media)
		return nil, err
	}
	return media, nil
}

func (s *ChatMediaService) uploadFiles(ctx context.Context, prefix string, files []*multipart.FileHeader) ([]chatmediamodel.ChatMedia, error) {
	media := make([]chatmediamodel.ChatMedia, len(files))
	errCh := make(chan error, len(files))
	var wg sync.WaitGroup

	for i, header := range files {
		i, header := i, header
		wg.Add(1)
		go func() {
			defer wg.Done()

			file, err := header.Open()
			if err != nil {
				errCh <- err
				return
			}
			defer file.Close()

			mediaType, err := chatmediamodel.ValidateChatMediaFile(file, header.Header.Get("Content-Type"))
			if err != nil {
				errCh <- err
				return
			}

			objectName, err := s.storage.Upload(ctx, prefix, file, header)
			if err != nil {
				errCh <- err
				return
			}

			media[i] = chatmediamodel.ChatMedia{
				ObjectName: objectName,
				MediaType:  mediaType,
				FileSize:   header.Size,
			}
		}()
	}

	wg.Wait()
	close(errCh)
	for err := range errCh {
		if err != nil {
			return media, err
		}
	}
	return media, nil
}

func (s *ChatMediaService) Drop(ctx context.Context, media []chatmediamodel.ChatMedia) {
	for _, item := range media {
		if item.ObjectName == "" {
			continue
		}
		if err := s.storage.Delete(ctx, item.ObjectName); err != nil {
			log.Printf("chat media orphan: %s: %v", item.ObjectName, err)
		}
	}
}

func (s *ChatMediaService) GetByChatIDs(chatIDs []uint) ([]chatmediamodel.ChatMedia, error) {
	return s.mediaRepo.FindByChatIDs(chatIDs)
}

func (s *ChatMediaService) GetURL(objectName string) string {
	return s.storage.GetURL(objectName)
}

func (s *ChatMediaService) GeneratePresignedURL(ctx context.Context, objectName string) (string, error) {
	return s.storage.GeneratePresignedURL(ctx, objectName)
}

func (s *ChatMediaService) SmallPresignedURL(ctx context.Context, objectName string) (string, error) {
	return s.storage.GeneratePresignedURL(ctx, s.storage.SmallCopy(objectName))
}
