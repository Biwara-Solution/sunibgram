package authuc_test

import (
	"testing"

	authuc "github.com/sunibgram/application/usecase/auth"
	verificationuc "github.com/sunibgram/application/usecase/verification"
	verificationcodemodel "github.com/sunibgram/domain/model/verification_code"
	sessionrepo "github.com/sunibgram/infrastructure/repository/session"
	userrepo "github.com/sunibgram/infrastructure/repository/user"
	verificationrepo "github.com/sunibgram/infrastructure/repository/verification"
	"github.com/sunibgram/infrastructure/testdb"
	"golang.org/x/crypto/bcrypt"
)

// Someone who only knows the email cannot use the moment after its owner verified the code.
func TestForgotPasswordNeedsTheCode(t *testing.T) {
	t.Setenv("OTP_HMAC_SECRET", "test")
	db, c := testdb.Open(t)
	code, err := bcrypt.GenerateFromPassword([]byte("246810"), bcrypt.MinCost)
	if err != nil {
		t.Fatal(err)
	}
	if err := db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (1, 'u1', 'u1', 'u1@binus.ac.id', '', (SELECT min(role_id) FROM roles))").Error; err != nil {
		t.Fatal(err)
	}
	if err := db.Exec("INSERT INTO verification_codes (email, code, type, expires_at, used, created_at) VALUES ('u1@binus.ac.id', ?, 'FORGOT_PASSWORD', now() + interval '10 minutes', false, now())", string(code)).Error; err != nil {
		t.Fatal(err)
	}
	users, codes := userrepo.NewUserRepository(db, db, c), verificationrepo.NewVerificationRepository(db, db)
	auth := authuc.NewAuthService(users, sessionrepo.NewSessionRepository(db, c), nil, codes, nil, nil, nil, c, &hub{}, nil)
	verify := verificationuc.NewVerificationService(codes, users, nil, c)

	if err := auth.ForgotPassword("u1@binus.ac.id", "246810", "Newpassword1"); err == nil {
		t.Error("a code that was not verified changed the password")
	}
	if err := verify.VerifyCode("u1@binus.ac.id", "246810", verificationcodemodel.VerificationTypeForgotPassword); err != nil {
		t.Fatal(err)
	}
	for _, wrong := range []string{"", "000000"} {
		if err := auth.ForgotPassword("u1@binus.ac.id", wrong, "Newpassword1"); err == nil {
			t.Errorf("code %q changed the password", wrong)
		}
	}
	if err := auth.ForgotPassword("u1@binus.ac.id", "246810", "Newpassword1"); err != nil {
		t.Fatal(err)
	}
	if err := auth.ForgotPassword("u1@binus.ac.id", "246810", "Newpassword2"); err == nil {
		t.Error("one code changed the password twice")
	}
}
