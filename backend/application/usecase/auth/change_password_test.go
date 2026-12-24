package authuc_test

import (
	"context"
	"slices"
	"testing"
	"time"

	authuc "github.com/sunibgram/application/usecase/auth"
	sockethubsvciface "github.com/sunibgram/domain/service/socket_hub"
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
	for _, sid := range []string{"phone", "laptop"} {
		_ = c.Set(ctx, "session:"+sid, 1, time.Minute)
		_ = c.SAdd(ctx, "user_sessions:1", sid, time.Minute)
	}
	h := &hub{}
	auth := authuc.NewAuthService(userrepo.NewUserRepository(db, db, c), nil, verificationrepo.NewVerificationRepository(db, db), nil, nil, nil, c, h, nil)

	if err := auth.ChangePassword(1, "u1@test", "Newpassword1", "phone"); err != nil {
		t.Fatal(err)
	}
	var uid uint
	if err := c.Get(ctx, "session:phone", &uid); err != nil {
		t.Error("this device was signed out")
	}
	if err := c.Get(ctx, "session:laptop", &uid); err == nil {
		t.Error("the other device is still signed in")
	}
	if left, _ := c.SMembers(ctx, "user_sessions:1"); !slices.Equal(left, []string{"phone"}) || !slices.Equal(h.ended, []string{"laptop"}) {
		t.Errorf("sessions left %v, connections closed %v", left, h.ended)
	}
	if err := auth.ChangePassword(1, "u1@test", "Newpassword2", "phone"); err == nil {
		t.Error("one code changed the password twice")
	}
}
