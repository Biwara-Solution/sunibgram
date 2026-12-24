package main

import (
	"context"
	"log"
	"os"
	"os/signal"
	"syscall"

	"github.com/sunibgram/cmd/bootstrap"
)

func main() {
	// A new version starts with a stop signal to the old one.
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()

	db := bootstrap.NewDatabase()
	redisCache := bootstrap.NewCache()
	ext := bootstrap.NewExternal(ctx, redisCache)
	repos := bootstrap.NewRepositories(db, redisCache)
	svcs := bootstrap.NewServices(repos, ext, redisCache)
	ctrls := bootstrap.NewControllers(svcs, ext, redisCache)
	app := bootstrap.NewServer(ctx, db, ctrls, svcs, ext, redisCache)

	bootstrap.StartJobs(ctx, db, repos, svcs)
	emailsSent := bootstrap.StartEmailWorkers(ctx, ext.Email)

	if err := bootstrap.Serve(ctx, app); err != nil {
		log.Fatal(err)
	}
	emailsSent()
}
