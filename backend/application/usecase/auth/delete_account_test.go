package authuc_test

import (
	"context"
	"errors"
	"slices"
	"strings"
	"testing"
	"time"

	"golang.org/x/crypto/bcrypt"

	authuc "github.com/sunibgram/application/usecase/auth"
	storageuc "github.com/sunibgram/application/usecase/storage"
	authsvciface "github.com/sunibgram/domain/service/auth"
	emailsvciface "github.com/sunibgram/domain/service/email"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
	storagesvciface "github.com/sunibgram/domain/service/storage"
	sessionrepo "github.com/sunibgram/infrastructure/repository/session"
	userrepo "github.com/sunibgram/infrastructure/repository/user"
	"github.com/sunibgram/infrastructure/testdb"
)

type mail struct {
	emailsvciface.IEmailService
	sent []string
}

func (m *mail) SendLoginAlert(string, string, string) error { return nil }
func (m *mail) SendAccountDeletion(to string, at time.Time) error {
	m.sent = append(m.sent, to+" "+at.Format(time.DateOnly))
	return nil
}

type notices struct {
	notificationsvciface.INotificationService
	about chan string
}

func (m *mail) SendAccountDeleted(to string) error {
	m.sent = append(m.sent, to+" gone")
	return nil
}

func (m *mail) SendAccountClosed(to, reason string) error {
	m.sent = append(m.sent, to+" closed: "+reason)
	return nil
}

func (n *notices) SendAboutEvent(kind, eventID string) error {
	n.about <- kind + " " + eventID
	return nil
}

type files struct {
	storagesvciface.IStorageService
	deleted []string
	down    bool
}

func (f *files) Delete(_ context.Context, name string) error {
	if f.down {
		return errors.New("storage does not answer")
	}
	f.deleted = append(f.deleted, name)
	return nil
}

func TestDeleteAccount(t *testing.T) {
	t.Setenv("JWT_SECRET", "test")
	db, c := testdb.Open(t)
	ctx := context.Background()
	hash, _ := bcrypt.GenerateFromPassword([]byte("Password1"), bcrypt.MinCost)
	run := func(sql string, args ...any) {
		t.Helper()
		if err := db.Exec(sql, args...).Error; err != nil {
			t.Fatal(err)
		}
	}
	run(`INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', ?,
		(SELECT role_id FROM roles WHERE name = 'user') FROM generate_series(1, 2) i`, string(hash))
	run("INSERT INTO user_profiles (user_id, avatar_object_name) VALUES (1, 'avatar/1.jpg')")
	run(`INSERT INTO events (id, user_id, title, status, start_time, end_time, participant_count)
		VALUES ('party', 1, 'Party', 'approved', now() + interval '1 day', now() + interval '2 days', 1)`)
	run("INSERT INTO event_participants (event_id, user_id, joined_at) VALUES ('party', 2, now())")

	h, m, n, f := &hub{}, &mail{}, &notices{about: make(chan string, 1)}, &files{}
	auth := authuc.NewAuthService(userrepo.NewUserRepository(db, db, c), sessionrepo.NewSessionRepository(db, c), nil, nil, nil, storageuc.NewStorageUsecase(f), m, c, h, n)
	login := func() (bool, error) {
		pair, err := auth.Login("u1@test", "Password1", authsvciface.LoginMeta{IP: "1"})
		return pair.Kept, err
	}
	accounts := func() (count int) {
		t.Helper()
		if err := db.Raw("SELECT count(*) FROM users").Scan(&count).Error; err != nil {
			t.Fatal(err)
		}
		return count
	}
	signedIn := func() (count int) {
		t.Helper()
		if err := db.Raw("SELECT count(*) FROM sessions WHERE user_id = 1").Scan(&count).Error; err != nil {
			t.Fatal(err)
		}
		return count
	}
	if kept, err := login(); err != nil || kept {
		t.Fatalf("a normal login: kept %v (%v)", kept, err)
	}

	if _, err := auth.RequestDeletion(ctx, "u1@test", "wrong"); err == nil || err.Error() != "wrong password" {
		t.Errorf("wrong password: %v", err)
	}
	run("UPDATE users SET role_id = (SELECT role_id FROM roles WHERE name = 'admin') WHERE user_id = 1")
	if _, err := auth.RequestDeletion(ctx, "u1@test", "Password1"); err == nil {
		t.Error("the only admin of the app can leave")
	}
	if signedIn() != 1 {
		t.Error("refused, but signed out")
	}
	run("UPDATE users SET role_id = (SELECT role_id FROM roles WHERE name = 'user') WHERE user_id = 1")
	at, err := auth.RequestDeletion(ctx, "u1@test", "Password1")
	if days := time.Until(at).Hours() / 24; err != nil || days < 29.9 || days > 30.1 {
		t.Fatalf("deleted at %v (%v)", at, err)
	}
	if left := signedIn(); left != 0 || len(h.ended) != 1 {
		t.Errorf("sessions left %d, connections closed %v", left, h.ended)
	}
	if want := []string{"u1@test " + at.Format(time.DateOnly)}; !slices.Equal(m.sent, want) {
		t.Errorf("emails %v, want %v", m.sent, want)
	}
	select {
	case got := <-n.about:
		if got != "event_cancelled party" {
			t.Errorf("notice %q", got)
		}
	case <-time.After(5 * time.Second):
		t.Error("people who joined the event were not told")
	}

	for _, want := range []bool{true, false} { // the second login is a normal one
		if kept, err := login(); err != nil || kept != want {
			t.Errorf("login: kept %v, want %v (%v)", kept, want, err)
		}
	}
	if err := auth.DeleteDueAccounts(ctx); err != nil || accounts() != 2 {
		t.Fatalf("an account that was kept is gone (%v)", err)
	}

	if _, err := auth.RequestDeletion(ctx, "u1@test", "Password1"); err != nil {
		t.Fatal(err)
	}
	run("UPDATE users SET delete_after = now() - interval '1 minute' WHERE user_id = 1")
	if _, err := login(); !errors.Is(err, authsvciface.ErrWrongLogin) {
		t.Errorf("login after the last day: %v", err)
	}
	f.down = true
	if err := auth.DeleteDueAccounts(ctx); err == nil || accounts() != 2 {
		t.Errorf("without its files deleted the account must stay for the next try (%v)", err)
	}
	f.down = false
	for range 2 {
		if err := auth.DeleteDueAccounts(ctx); err != nil || accounts() != 1 {
			t.Errorf("the account is still there (%v)", err)
		}
	}
	if gone := slices.Index(m.sent, "u1@test gone"); gone != len(m.sent)-1 {
		t.Errorf("one email after the account is gone, got %v", m.sent)
	}
	if !slices.Equal(f.deleted, []string{"avatar/1.jpg"}) {
		t.Errorf("deleted files %v", f.deleted)
	}
}

func TestCloseAccount(t *testing.T) {
	t.Setenv("JWT_SECRET", "test")
	db, c := testdb.Open(t)
	ctx := context.Background()
	hash, _ := bcrypt.GenerateFromPassword([]byte("Password1"), bcrypt.MinCost)
	if err := db.Exec(`INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@binus.ac.id', ?,
		(SELECT role_id FROM roles WHERE name = CASE WHEN i = 1 THEN 'admin' ELSE 'user' END) FROM generate_series(1, 2) i`, string(hash)).Error; err != nil {
		t.Fatal(err)
	}
	h, m, users := &hub{}, &mail{}, userrepo.NewUserRepository(db, db, c)
	auth := authuc.NewAuthService(users, sessionrepo.NewSessionRepository(db, c), nil, nil, nil, nil, m, c, h, nil)
	login := func() error {
		_, err := auth.Login("u2@binus.ac.id", "Password1", authsvciface.LoginMeta{IP: "1"})
		return err
	}
	if err := login(); err != nil {
		t.Fatal(err)
	}
	for name, err := range map[string]error{
		"no reason":  auth.CloseAccount(ctx, 1, 2, " "),
		"an admin":   auth.CloseAccount(ctx, 1, 1, "spam"),
		"nobody":     auth.CloseAccount(ctx, 1, 99, "spam"),
		"not closed": auth.ReopenAccount(2),
	} {
		if err == nil {
			t.Errorf("%s: no refusal", name)
		}
	}
	if len(h.ended) != 0 {
		t.Error("refused, but signed out")
	}

	if err := auth.CloseAccount(ctx, 1, 2, "spam"); err != nil {
		t.Fatal(err)
	}
	if len(h.ended) != 1 || !slices.Equal(m.sent, []string{"u2@binus.ac.id closed: spam"}) {
		t.Errorf("connections closed %v, emails %v", h.ended, m.sent)
	}
	if err := login(); !errors.Is(err, authsvciface.ErrAccountClosed) {
		t.Errorf("login to a closed account: %v", err)
	}
	if _, err := users.FindByID(2); err == nil {
		t.Error("others still see the account")
	}
	if taken, err := users.ExistsByEmail("u2@binus.ac.id"); err != nil || !taken {
		t.Error("the same email can make a new account")
	}
	if kept, _ := users.KeepAccount(2); kept {
		t.Error("the owner opened it again")
	}
	if due, err := users.DueForDeletion(ctx); err != nil || len(due) != 0 {
		t.Errorf("the job would delete it: %v (%v)", due, err)
	}
	if list, total, err := users.FindForAdmin("", "", 1, 20); err != nil || total != 2 || (list[0].ClosedAt == nil) == (list[1].ClosedAt == nil) {
		t.Errorf("admins see %d accounts (%v)", total, err)
	}

	if err := sessionrepo.NewSessionRepository(db, c).Open(ctx, "late", 2, time.Hour); err == nil {
		t.Error("a login that began before the close got a session")
	}
	if _, err := users.StartDeletion(2, time.Now(), func() error { return nil }); err == nil {
		t.Error("a closed account was put up for deletion, so its email would be free again")
	}

	if err := auth.ReopenAccount(2); err != nil {
		t.Fatal(err)
	}
	if err := login(); err != nil {
		t.Errorf("open again, but no login: %v", err)
	}
}

func TestDeletionStopsGuessing(t *testing.T) {
	db, c := testdb.Open(t)
	if err := db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (1, 'u1', 'u1', 'u1@test', 'x', 1)").Error; err != nil {
		t.Fatal(err)
	}
	auth := authuc.NewAuthService(userrepo.NewUserRepository(db, db, c), sessionrepo.NewSessionRepository(db, c), nil, nil, nil, nil, &mail{}, c, &hub{}, nil)
	for i := 1; ; i++ {
		_, err := auth.RequestDeletion(context.Background(), "u1@test", "guess")
		if err != nil && strings.HasPrefix(err.Error(), "try again in") {
			break
		}
		if i > 10 {
			t.Fatal("ten guesses and no limit")
		}
	}
}
