package bootstrap

import (
	"context"

	emailuc "github.com/sunibgram/application/usecase/email"
	storageuc "github.com/sunibgram/application/usecase/storage"
	emailsvciface "github.com/sunibgram/domain/service/email"
	sockethubsvciface "github.com/sunibgram/domain/service/socket_hub"
	"github.com/sunibgram/infrastructure/cache"
	infraemail "github.com/sunibgram/infrastructure/email"
	infrasocket "github.com/sunibgram/infrastructure/socket"
	"github.com/sunibgram/infrastructure/storage"
)

const emailWorkerCount = 4

type External struct {
	Storage   *storageuc.StorageUsecase
	Email     emailsvciface.IEmailService
	SocketHub sockethubsvciface.IHub
}

func NewExternal(c *cache.Cache) *External {
	return &External{
		Storage:   storageuc.NewStorageUsecase(storage.NewS3Client()),
		Email:     emailuc.NewEmailService(infraemail.NewSMTPClient(), c),
		SocketHub: infrasocket.NewHub(context.Background(), c),
	}
}

func StartEmailWorkers(svc emailsvciface.IEmailService) {
	for i := 0; i < emailWorkerCount; i++ {
		go svc.StartWorker(context.Background())
	}
}
