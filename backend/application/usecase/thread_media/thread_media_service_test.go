package threadmediauc

import (
	"bytes"
	"context"
	"errors"
	"mime/multipart"
	"testing"

	storageuc "github.com/sunibgram/application/usecase/storage"
	threadmodel "github.com/sunibgram/domain/model/thread"
	threadmediamodel "github.com/sunibgram/domain/model/thread_media"
	threadrepoiface "github.com/sunibgram/domain/repository/thread"
	threadmediarepoiface "github.com/sunibgram/domain/repository/thread_media"
	storagesvciface "github.com/sunibgram/domain/service/storage"
)

type posts struct {
	threadrepoiface.IThreadRepository
}

func (posts) FindByID(uint) (*threadmodel.Thread, error) {
	return &threadmodel.Thread{ThreadID: 1, UserID: 1}, nil
}

type photos struct {
	threadmediarepoiface.IThreadMediaRepository
	deleted []uint
}

func (*photos) FindByThreadID(uint) ([]threadmediamodel.ThreadMedia, error) {
	return []threadmediamodel.ThreadMedia{{MediaID: 7, ThreadID: 1, ObjectName: "post/old.png"}}, nil
}

func (p *photos) DeleteByIDs(ids []uint) ([]threadmediamodel.ThreadMedia, error) {
	p.deleted = append(p.deleted, ids...)
	return p.FindByThreadID(1)
}

type brokenStorage struct {
	storagesvciface.IStorageService
	deleted []string
}

func (*brokenStorage) Upload(context.Context, string, multipart.File, int64, string) error {
	return errors.New("storage is away")
}

func (b *brokenStorage) Delete(_ context.Context, name string) error {
	b.deleted = append(b.deleted, name)
	return nil
}

func TestFailedUploadKeepsTheOldPhoto(t *testing.T) {
	var body bytes.Buffer
	w := multipart.NewWriter(&body)
	part, _ := w.CreateFormFile("files", "new.png")
	part.Write([]byte("\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR"))
	w.Close()
	form, err := multipart.NewReader(&body, w.Boundary()).ReadForm(1 << 20)
	if err != nil {
		t.Fatal(err)
	}

	media, storage := &photos{}, &brokenStorage{}
	s := &ThreadMediaService{threadRepo: posts{}, mediaRepo: media, storage: storageuc.NewStorageUsecase(storage)}
	err = s.UpdateGranular(context.Background(), 1, 1, nil, form.File["files"])
	if err == nil || err.Error() != "storage is away" {
		t.Fatalf("error = %v", err)
	}
	if len(media.deleted)+len(storage.deleted) > 0 {
		t.Errorf("lost %v %v", media.deleted, storage.deleted)
	}
}
