package authuc_test

import (
	"context"
	"errors"
	"testing"

	authuc "github.com/sunibgram/application/usecase/auth"
	verificationuc "github.com/sunibgram/application/usecase/verification"
	usermodel "github.com/sunibgram/domain/model/user"
	userprofilemodel "github.com/sunibgram/domain/model/user_profile"
	verificationcodemodel "github.com/sunibgram/domain/model/verification_code"
	authsvciface "github.com/sunibgram/domain/service/auth"
	emailsvciface "github.com/sunibgram/domain/service/email"
	"github.com/sunibgram/infrastructure/cache"
	rolerepo "github.com/sunibgram/infrastructure/repository/role"
	userrepo "github.com/sunibgram/infrastructure/repository/user"
	verificationrepo "github.com/sunibgram/infrastructure/repository/verification"
	"github.com/sunibgram/infrastructure/testdb"
)

type inbox struct {
	emailsvciface.IEmailService
	code   string
	alerts int
}

func (i *inbox) SendWelcomeOTP(_, code string) error       { i.code = code; return nil }
func (i *inbox) SendPasswordResetOTP(_, code string) error { i.code = code; return nil }
func (i *inbox) SendLoginAlert(_, _, _ string) error       { i.alerts++; return nil }

// The whole way of a new student: code, account, log in, stay in, log out, forgotten password.
func TestSignUpLogInAndReset(t *testing.T) {
	t.Setenv("JWT_SECRET", "only-for-this-test")
	db, c := testdb.Open(t)
	ctx := context.Background()
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	mail, h := &inbox{}, &hub{}
	users, codes := userrepo.NewUserRepository(db, db, c), verificationrepo.NewVerificationRepository(db, db)
	verify := verificationuc.NewVerificationService(codes, users, mail, c)
	with := func(c *cache.Cache) authsvciface.IAuthService {
		return authuc.NewAuthService(users, rolerepo.NewRoleRepository(db, db), codes, nil, nil, mail, c, h, nil)
	}
	auth := with(c)
	const email = "ana.new@binus.ac.id"
	const register, forgot = verificationcodemodel.VerificationTypeRegister, verificationcodemodel.VerificationTypeForgotPassword

	if err := verify.SendCode("ana@gmail.com", register); err == nil {
		t.Error("a code went to an address outside the university")
	}
	must(verify.SendCode(email, register))
	account := func(name, code string) authsvciface.RegisterInput {
		campus := uint(1)
		return authsvciface.RegisterInput{
			User:            &usermodel.User{Name: "Ana", UserName: name, Email: email, Password: "Password123", TermsAccepted: true},
			ConfirmPassword: "Password123", Code: code, FacultyLocationID: &campus,
			Profile: &userprofilemodel.UserProfile{Gender: userprofilemodel.GenderFemale},
		}
	}
	if _, err := auth.Register(ctx, account("ana_new", mail.code)); err == nil {
		t.Error("an account without a checked code")
	}
	if err := verify.VerifyCode(email, "wrong", register); err == nil {
		t.Error("a wrong code passed")
	}
	must(verify.VerifyCode(email, mail.code, register))
	if _, err := auth.Register(ctx, account("ana_new", "000000")); err == nil {
		t.Error("an account without the code itself")
	}
	pair, err := auth.Register(ctx, account("ana_new", mail.code))
	must(err)
	if pair.SID == "" || pair.AccessToken == "" {
		t.Error("the new student is not signed in")
	}
	if free, err := auth.IsUsernameAvailable("ANA_New"); err != nil || free {
		t.Errorf("the same name in capitals is free: %v %v", free, err)
	}

	phone := authsvciface.LoginMeta{UserAgent: "phone", IP: "10.0.0.1"}
	if _, err := auth.Login(email, "Password124", phone); !errors.Is(err, authsvciface.ErrWrongLogin) {
		t.Errorf("wrong password: %v", err)
	}
	pair, err = auth.Login(email, "Password123", phone)
	must(err)
	if _, err = auth.Login(email, "Password123", phone); err != nil || mail.alerts != 1 {
		t.Errorf("%d emails for the same phone, want 1 (%v)", mail.alerts, err)
	}
	if _, err := auth.RefreshToken(ctx, pair.SID); err != nil {
		t.Errorf("a signed-in student is sent away: %v", err)
	}
	must(auth.Logout(ctx, pair.SID))
	if _, err := auth.RefreshToken(ctx, pair.SID); !errors.Is(err, authsvciface.ErrSessionRevoked) {
		t.Errorf("signed out, but refresh says %v", err)
	}

	pair, err = auth.Login(email, "Password123", phone)
	must(err)
	must(verify.SendCode(email, forgot))
	must(verify.VerifyCode(email, mail.code, forgot))

	// Without Redis nobody can be signed out, so the password must not change either.
	t.Setenv("REDIS_ADDR", "127.0.0.1:1")
	if err := with(cache.New()).ForgotPassword(email, mail.code, "Password999"); err == nil {
		t.Error("it said the password was reset, but the other devices stayed signed in")
	}
	if _, err := auth.Login(email, "Password123", phone); err != nil {
		t.Errorf("the password changed after all: %v", err)
	}
	must(auth.ForgotPassword(email, mail.code, "Password999"))
	if _, err := auth.RefreshToken(ctx, pair.SID); !errors.Is(err, authsvciface.ErrSessionRevoked) {
		t.Errorf("a reset leaves the old device signed in: %v", err)
	}
	if _, err := auth.Login(email, "Password999", phone); err != nil {
		t.Error(err)
	}
}
