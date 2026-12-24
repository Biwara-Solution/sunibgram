package authuc_test

import (
	"context"
	"slices"
	"testing"
	"time"

	authuc "github.com/sunibgram/application/usecase/auth"
	sockethubsvciface "github.com/sunibgram/domain/service/socket_hub"
	sessionrepo "github.com/sunibgram/infrastructure/repository/session"
	userrepo "github.com/sunibgram/infrastructure/repository/user"
	verificationrepo "github.com/sunibgram/infrastructure/repository/verification"
	"github.com/sunibgram/infrastructure/testdb"
)

type hub struct {
	sockethubsvciface.IHub
	ended []string
}

func (h *hub) EndSessions(ids ...string) { h.ended = append(h.ended, ids...) }

// Changing the password signs out the other devices, not the one in the hand.
func TestChangePasswordKeepsThisDevice(t *testing.T) {
	db, c := testdb.Open(t)
	ctx := context.Background()
	for _, sql := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (1, 'u1', 'u1', 'u1@test', '', (SELECT min(role_id) FROM roles))",
		"INSERT INTO verification_codes (email, code, type, expires_at, used, created_at) VALUES ('u1@test', 'x', 'CHANGE_PASSWORD', now() + interval '10 minutes', true, now())",
	} {
		if err := db.Exec(sql).Error; err != nil {
			t.Fatal(err)
		}
	}
	sessions := sessionrepo.NewSessionRepository(db, c)
	for _, sid := range []string{"phone", "laptop"} {
		if err := sessions.Open(ctx, sid, 1, time.Minute); err != nil {
			t.Fatal(err)
		}
	}
	h := &hub{}
	auth := authuc.NewAuthService(userrepo.NewUserRepository(db, db, c), sessions, nil, verificationrepo.NewVerificationRepository(db, db), nil, nil, nil, c, h, nil)

	if err := auth.ChangePassword(1, "u1@test", "Newpassword1", "phone"); err != nil {
		t.Fatal(err)
	}
	if _, err := sessions.Find(ctx, "phone"); err != nil {
		t.Error("this device was signed out")
	}
	if _, err := sessions.Find(ctx, "laptop"); err == nil {
		t.Error("the other device is still signed in")
	}
	if !slices.Equal(h.ended, []string{"laptop"}) {
		t.Errorf("connections closed %v", h.ended)
	}
	if err := auth.ChangePassword(1, "u1@test", "Newpassword2", "phone"); err == nil {
		t.Error("one code changed the password twice")
	}
}
