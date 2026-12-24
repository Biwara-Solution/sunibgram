package sessionrepoiface

import (
	"context"
	"errors"
	"time"
)

// ErrNone means signed out, or never signed in. Every other error says nothing about the session.
var ErrNone = errors.New("session expired or revoked")

// ISessionRepository keeps who is signed in where. An id is the hash of the secret that the device has.
type ISessionRepository interface {
	Open(ctx context.Context, id string, userID uint, lasts time.Duration) error
	Find(ctx context.Context, id string) (userID uint, err error)
	// Renew lets the session last again from now, but never past its last day.
	Renew(ctx context.Context, id string, lasts time.Duration) (userID uint, err error)
	End(ctx context.Context, id string) error
	// EndAll ends every session of the person except one, and returns the ended ones.
	EndAll(ctx context.Context, userID uint, except string) ([]string, error)
	DeleteOld(ctx context.Context) error
}
