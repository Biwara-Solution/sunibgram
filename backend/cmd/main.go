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
	"github.com/sunibgram/infrastructure/scheduler"
)

func main() {
	// A new version starts with a stop signal to the old one.
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()

	bootstrap.CheckSettings()
	db := bootstrap.NewDatabase()
	redisCache := bootstrap.NewCache(db)
	ext := bootstrap.NewExternal(ctx, redisCache)
	repos := bootstrap.NewRepositories(db, redisCache)
	svcs := bootstrap.NewServices(repos, ext, redisCache)
	ctrls := bootstrap.NewControllers(svcs, ext, redisCache)
	jobs := bootstrap.Jobs(db, repos, svcs, ext)
	app := bootstrap.NewServer(ctx, db, ctrls, svcs, ext, redisCache, jobs)

	scheduler.Start(ctx, db.Write, jobs...)
	emailsSent := bootstrap.StartEmailWorkers(ctx, ext.Email)

	err := bootstrap.Serve(ctx, app)
	stop() // also when the server ended by itself: the email workers wait for it
	helper.FinishNotices(10 * time.Second)
	emailsSent()
	if err != nil {
		log.Fatal(err)
	}
}
