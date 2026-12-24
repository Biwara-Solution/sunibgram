package bootstrap

import (
	"context"
	"sync"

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

func NewExternal(ctx context.Context, c *cache.Cache) *External {
	return &External{
		Storage:   storageuc.NewStorageUsecase(storage.NewCOSClient(c)),
		Email:     emailuc.NewEmailService(infraemail.NewSMTPClient(), c),
		SocketHub: infrasocket.NewHub(ctx, c),
	}
}

// StartEmailWorkers returns a function that waits until the emails being sent are gone.
func StartEmailWorkers(ctx context.Context, svc emailsvciface.IEmailService) (wait func()) {
	var workers sync.WaitGroup
	for range emailWorkerCount {
		workers.Add(1)
		go func() {
			defer workers.Done()
			svc.StartWorker(ctx)
		}()
	}
	return workers.Wait
}
