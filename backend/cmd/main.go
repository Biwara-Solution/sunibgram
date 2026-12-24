package main

import (
	"context"
	"log"
	"os"
	"os/signal"
	"syscall"
	"time"

	"github.com/sunibgram/application/helper"
	"github.com/sunibgram/cmd/bootstrap"
)

func main() {
	// A new version starts with a stop signal to the old one.
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()

	bootstrap.CheckSettings()
	db := bootstrap.NewDatabase()
	redisCache := bootstrap.NewCache()
	ext := bootstrap.NewExternal(ctx, redisCache)
	repos := bootstrap.NewRepositories(db, redisCache)
	svcs := bootstrap.NewServices(repos, ext, redisCache)
	ctrls := bootstrap.NewControllers(svcs, ext, redisCache)
	app := bootstrap.NewServer(ctx, db, ctrls, svcs, ext, redisCache)

	bootstrap.StartJobs(ctx, db, repos, svcs, ext)
	emailsSent := bootstrap.StartEmailWorkers(ctx, ext.Email)

	err := bootstrap.Serve(ctx, app)
	stop() // also when the server ended by itself: the email workers wait for it
	helper.FinishNotices(10 * time.Second)
	emailsSent()
	if err != nil {
		log.Fatal(err)
	}
}
