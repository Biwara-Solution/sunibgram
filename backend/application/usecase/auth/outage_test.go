package authuc_test

import (
	"context"
	"errors"
	"testing"
	"time"

	authuc "github.com/sunibgram/application/usecase/auth"
	authsvciface "github.com/sunibgram/domain/service/auth"
	userrepo "github.com/sunibgram/infrastructure/repository/user"
	"github.com/sunibgram/infrastructure/testdb"
)

// A database that does not answer must not look like a wrong password or a closed session,
// because the app signs people out for those.
func TestDatabaseOutageSignsNobodyOut(t *testing.T) {
	db, c := testdb.Open(t)
	ctx := context.Background()
	for sid, user := range map[string]uint{"s1": 1, "s2": 2, "gone": 9} {
		if err := c.Set(ctx, "session:"+sid, user, time.Hour); err != nil {
			t.Fatal(err)
		}
	}
	auth := authuc.NewAuthService(userrepo.NewUserRepository(db, db, c), nil, nil, nil, nil, nil, c, &hub{}, nil)

	if _, err := auth.RefreshToken(ctx, "gone"); !errors.Is(err, authsvciface.ErrSessionRevoked) {
		t.Errorf("deleted account: got %v", err)
	}
	if _, err := auth.Login("nobody@binus.ac.id", "Password123", authsvciface.LoginMeta{}); !errors.Is(err, authsvciface.ErrWrongLogin) {
		t.Errorf("unknown email: got %v", err)
	}

	closed, stop := context.WithCancel(ctx)
	stop()
	down := db.WithContext(closed)
	auth = authuc.NewAuthService(userrepo.NewUserRepository(down, down, c), nil, nil, nil, nil, nil, c, &hub{}, nil)
	if _, err := auth.RefreshToken(ctx, "s1"); !errors.Is(err, authsvciface.ErrSessionTransient) {
		t.Errorf("refresh without a database: got %v", err)
	}
	if _, err := auth.Login("u1@binus.ac.id", "Password123", authsvciface.LoginMeta{}); err == nil || errors.Is(err, authsvciface.ErrWrongLogin) {
		t.Errorf("login without a database: got %v", err)
	}
}
