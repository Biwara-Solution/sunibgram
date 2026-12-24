package authuc_test

import (
	"context"
	"errors"
	"testing"

	authuc "github.com/sunibgram/application/usecase/auth"
	authsvciface "github.com/sunibgram/domain/service/auth"
	sessionrepo "github.com/sunibgram/infrastructure/repository/session"
	userrepo "github.com/sunibgram/infrastructure/repository/user"
	"github.com/sunibgram/infrastructure/testdb"
)

// A database that does not answer must not look like a wrong password or a closed session,
// because the app signs people out for those.
func TestDatabaseOutageSignsNobodyOut(t *testing.T) {
	db, c := testdb.Open(t)
	ctx := context.Background()
	auth := authuc.NewAuthService(userrepo.NewUserRepository(db, db, c), sessionrepo.NewSessionRepository(db, c), nil, nil, nil, nil, nil, c, &hub{}, nil)

	if _, err := auth.RefreshToken(ctx, "gone"); !errors.Is(err, authsvciface.ErrSessionRevoked) {
		t.Errorf("no session: got %v", err)
	}
	if _, err := auth.Login("nobody@binus.ac.id", "Password123", authsvciface.LoginMeta{}); !errors.Is(err, authsvciface.ErrWrongLogin) {
		t.Errorf("unknown email: got %v", err)
	}

	closed, stop := context.WithCancel(ctx)
	stop()
	down := db.WithContext(closed)
	auth = authuc.NewAuthService(userrepo.NewUserRepository(down, down, c), sessionrepo.NewSessionRepository(down, c), nil, nil, nil, nil, nil, c, &hub{}, nil)
	if _, err := auth.RefreshToken(closed, "s1"); !errors.Is(err, authsvciface.ErrSessionTransient) {
		t.Errorf("refresh without a database: got %v", err)
	}
	if _, err := auth.Login("u1@binus.ac.id", "Password123", authsvciface.LoginMeta{}); err == nil || errors.Is(err, authsvciface.ErrWrongLogin) {
		t.Errorf("login without a database: got %v", err)
	}
}
