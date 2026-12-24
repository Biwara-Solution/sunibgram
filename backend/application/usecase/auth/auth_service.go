package authuc

import (
	"context"
	"errors"
	"fmt"
	"log"
	"os"
	"slices"
	"strings"
	"time"
	"unicode/utf8"

	"github.com/golang-jwt/jwt/v5"
	"github.com/google/uuid"
	"golang.org/x/crypto/bcrypt"
	"gorm.io/gorm"

	"github.com/sunibgram/application/helper"
	storageuc "github.com/sunibgram/application/usecase/storage"
	verificationuc "github.com/sunibgram/application/usecase/verification"
	mediamodel "github.com/sunibgram/domain/model/media"
	rolemodel "github.com/sunibgram/domain/model/role"
	usermodel "github.com/sunibgram/domain/model/user"
	usersettingsmodel "github.com/sunibgram/domain/model/user_settings"
	verificationcodemodel "github.com/sunibgram/domain/model/verification_code"
	rolerepoiface "github.com/sunibgram/domain/repository/role"
	userrepoiface "github.com/sunibgram/domain/repository/user"
	usersettingsrepoiface "github.com/sunibgram/domain/repository/user_settings"
	verificationrepoiface "github.com/sunibgram/domain/repository/verification"
	authsvciface "github.com/sunibgram/domain/service/auth"
	emailsvciface "github.com/sunibgram/domain/service/email"
	sockethubsvciface "github.com/sunibgram/domain/service/socket_hub"
	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/infrastructure/ratelimit"
)

func accessTokenDuration() time.Duration {
	if v := os.Getenv("JWT_ACCESS_TOKEN_DURATION"); v != "" {
		if d, err := time.ParseDuration(v); err == nil {
			return d
		}
	}
	return time.Hour
}

func sessionDuration() time.Duration {
	if v := os.Getenv("JWT_SESSION_DURATION"); v != "" {
		if d, err := time.ParseDuration(v); err == nil {
			return d
		}
	}
	return 7 * 24 * time.Hour
}

type tokenKind string

const kindAccess tokenKind = "access"

type AuthService struct {
	userRepo         userrepoiface.IUserRepository
	roleRepo         rolerepoiface.IRoleRepository
	verificationRepo verificationrepoiface.IVerificationRepository
	userSettingsRepo usersettingsrepoiface.IUserSettingsRepository
	storageUsecase   *storageuc.StorageUsecase
	emailService     emailsvciface.IEmailService
	cache            *cache.Cache
	refreshLimiter   *ratelimit.RateLimiter
	loginFailures    *ratelimit.RateLimiter
	codeFailures     *ratelimit.RateLimiter
	hub              sockethubsvciface.IHub
}

func NewAuthService(
	userRepo userrepoiface.IUserRepository,
	roleRepo rolerepoiface.IRoleRepository,
	verificationRepo verificationrepoiface.IVerificationRepository,
	userSettingsRepo usersettingsrepoiface.IUserSettingsRepository,
	storageUsecase *storageuc.StorageUsecase,
	emailService emailsvciface.IEmailService,
	c *cache.Cache,
	hub sockethubsvciface.IHub,
) authsvciface.IAuthService {
	return &AuthService{
		userRepo:         userRepo,
		roleRepo:         roleRepo,
		verificationRepo: verificationRepo,
		userSettingsRepo: userSettingsRepo,
		storageUsecase:   storageUsecase,
		emailService:     emailService,
		cache:            c,
		refreshLimiter:   ratelimit.New(c, "auth_refresh", 60, time.Minute),
		loginFailures:    ratelimit.New(c, "login_fail", 10, 15*time.Minute),
		codeFailures:     ratelimit.New(c, "code_fail", 5, 10*time.Minute),
		hub:              hub,
	}
}

const refreshResultTTL = 3 * time.Second

func refreshResultKey(sid string) string {
	return fmt.Sprintf("refresh:result:%s", sid)
}

func sessionKey(sid string) string {
	return fmt.Sprintf("session:%s", sid)
}

func userSessionsKey(userID uint) string {
	return fmt.Sprintf("user_sessions:%d", userID)
}

// IsUsernameAvailable reports whether a username is free. Public (used by the
// signup form before the user has a token); reuses the same uniqueness check
// Register relies on so the two never disagree.
func (s *AuthService) IsUsernameAvailable(username string) (bool, error) {
	username = strings.TrimSpace(username)
	if username == "" {
		return false, errors.New("username is required")
	}
	exists, err := s.userRepo.ExistsByUserName(username)
	if err != nil {
		return false, err
	}
	return !exists, nil
}

// Register creates an account atomically. All fallible external work (image
// validation + S3 upload) happens before any DB write, and the user, profile,
// settings, and faculty assignment are persisted in a single transaction
// (userRepo.RegisterAccount). A failure at any step leaves nothing behind, so a
// retry with the same email is not blocked by a half-created orphan row.
func (s *AuthService) Register(ctx context.Context, input authsvciface.RegisterInput) (usermodel.TokenPair, error) {
	var none usermodel.TokenPair
	user := input.User
	profile := input.Profile

	if user.Password != input.ConfirmPassword {
		return none, errors.New("password and confirm password do not match")
	}
	if err := user.ValidateRegister(); err != nil {
		return none, err
	}
	if profile == nil {
		return none, errors.New("profile is required")
	}
	if err := profile.ValidateRequiredFields(); err != nil {
		return none, err
	}
	if input.FacultyLocationID == nil {
		return none, errors.New("faculty location is required")
	}
	profile.FacultyLocationID = input.FacultyLocationID

	if err := s.confirmCode(user.Email, input.Code, verificationcodemodel.VerificationTypeRegister); err != nil {
		return none, err
	}

	// Fail fast on bad image types before any side effect (S3 upload / DB write).
	if input.Avatar != nil {
		if err := mediamodel.ValidateImageExt(input.Avatar.Filename); err != nil {
			return none, err
		}
	}
	if input.Banner != nil {
		if err := mediamodel.ValidateImageExt(input.Banner.Filename); err != nil {
			return none, err
		}
	}

	emailExists, err := s.userRepo.ExistsByEmail(user.Email)
	if err != nil {
		return none, err
	}
	if emailExists {
		return none, errors.New("email already registered")
	}

	usernameExists, err := s.userRepo.ExistsByUserName(user.UserName)
	if err != nil {
		return none, err
	}
	if usernameExists {
		return none, errors.New("username already taken")
	}

	defaultRole, err := s.roleRepo.FindByName(rolemodel.DefaultRoleName)
	if err != nil {
		return none, errors.New("default role not found, contact administrator")
	}
	user.RoleID = defaultRole.RoleID

	hashed, err := bcrypt.GenerateFromPassword([]byte(user.Password), bcrypt.DefaultCost)
	if err != nil {
		return none, err
	}
	user.Password = string(hashed)

	// Upload media before any DB write so a failed/slow upload never orphans an
	// account. helper.UploadImage re-validates size/ext/content.
	if input.Avatar != nil {
		objectName, err := helper.UploadImage(ctx, s.storageUsecase, input.Avatar, "avatar")
		if err != nil {
			return none, err
		}
		profile.AvatarObjectName = objectName
	}
	if input.Banner != nil {
		objectName, err := helper.UploadImage(ctx, s.storageUsecase, input.Banner, "banner")
		if err != nil {
			return none, err
		}
		profile.BannerObjectName = objectName
	}
	if bio := strings.TrimSpace(input.Bio); bio != "" {
		if utf8.RuneCountInString(bio) > 500 {
			return none, errors.New("bio must be 500 characters or less")
		}
		profile.Bio = bio
	}

	if err := s.userRepo.RegisterAccount(user, profile, &usersettingsmodel.UserSettings{}, input.FacultyID); err != nil {
		// No row landed — best-effort delete the just-uploaded objects so a failed
		// registration doesn't leak orphaned media in the bucket.
		if profile.AvatarObjectName != "" {
			_ = s.storageUsecase.Delete(ctx, profile.AvatarObjectName)
		}
		if profile.BannerObjectName != "" {
			_ = s.storageUsecase.Delete(ctx, profile.BannerObjectName)
		}
		return none, err
	}
	// The account exists from here on. Without a session the person logs in by hand.
	pair, _ := s.openSession(user)
	return pair, nil
}

// ChangePassword changes a logged-in user's password after an email OTP of type
// CHANGE_PASSWORD has been verified server-side. Identity comes from the JWT
// (userID); email is the account email from claims and must match the account.
func (s *AuthService) ChangePassword(userID uint, email, newPassword, keepSID string) error {
	if _, err := s.verificationRepo.FindVerifiedByEmailAndType(email, verificationcodemodel.VerificationTypeChangePassword); err != nil {
		return errors.New("otp not verified or expired, please verify your otp first")
	}

	user, err := s.userRepo.FindByID(userID)
	if err != nil {
		return errors.New("user not found")
	}
	if user.Email != email {
		return errors.New("email mismatch")
	}

	if err := usermodel.ValidatePassword(newPassword); err != nil {
		return err
	}

	hashed, err := bcrypt.GenerateFromPassword([]byte(newPassword), bcrypt.DefaultCost)
	if err != nil {
		return err
	}

	if err := s.userRepo.UpdatePassword(userID, string(hashed)); err != nil {
		return err
	}

	_ = s.verificationRepo.DeleteByEmailAndType(email, verificationcodemodel.VerificationTypeChangePassword)
	s.revokeSessions(context.Background(), userID, keepSID)
	return nil
}

// confirmCode asks for the verified code again. Knowing only the email of someone who
// just verified theirs is not enough to act in their place.
func (s *AuthService) confirmCode(email, code string, t verificationcodemodel.VerificationType) error {
	key := string(t) + ":" + email
	if err := s.codeFailures.Check(key); err != nil {
		return err
	}
	record, err := s.verificationRepo.FindVerifiedByEmailAndType(email, t)
	if err != nil {
		return errors.New("otp not verified or expired, please verify your otp first")
	}
	if !verificationuc.VerifyOTPHash(record.Code, code) {
		s.codeFailures.Fail(key)
		return errors.New("invalid code")
	}
	return nil
}

func (s *AuthService) ForgotPassword(email, code, newPassword string) error {
	if err := s.confirmCode(email, code, verificationcodemodel.VerificationTypeForgotPassword); err != nil {
		return err
	}

	if err := usermodel.ValidatePassword(newPassword); err != nil {
		return err
	}

	user, err := s.userRepo.FindByEmail(email)
	if err != nil {
		return errors.New("user not found")
	}

	hashed, err := bcrypt.GenerateFromPassword([]byte(newPassword), bcrypt.DefaultCost)
	if err != nil {
		return err
	}

	if err := s.userRepo.UpdatePassword(user.UserID, string(hashed)); err != nil {
		return err
	}

	_ = s.verificationRepo.DeleteByEmailAndType(email, verificationcodemodel.VerificationTypeForgotPassword)
	s.revokeSessions(context.Background(), user.UserID, "")
	return nil
}

// revokeSessions signs the user out everywhere, but not in the session keepSID.
func (s *AuthService) revokeSessions(ctx context.Context, userID uint, keepSID string) {
	sids, err := s.cache.SMembers(ctx, userSessionsKey(userID))
	if err != nil {
		return
	}
	sids = slices.DeleteFunc(sids, func(sid string) bool { return sid == keepSID })
	for _, sid := range sids {
		_ = s.cache.Delete(ctx, sessionKey(sid))
		_ = s.cache.SRem(ctx, userSessionsKey(userID), sid)
	}
	s.hub.EndSessions(sids...)
}

// Login validates credentials, opens a session, and fires a "new sign-in"
// notification email. The login succeeds immediately; the email is informational
// only (no revoke links — those are prefetched by webmail scanners and would kill
// the fresh session). meta carries the request's User-Agent and IP for the notice.
// To evict an unrecognized session, the owner resets their password, which calls
// revokeSessions.
func (s *AuthService) Login(email, password string, meta authsvciface.LoginMeta) (usermodel.TokenPair, error) {
	// Counted per account and address, so guessing from elsewhere does not lock the owner out.
	attempt := strings.ToLower(strings.TrimSpace(email)) + ":" + meta.IP
	if err := s.loginFailures.Check(attempt); err != nil {
		return usermodel.TokenPair{}, err
	}
	user, err := s.userRepo.FindByEmail(email)
	if errors.Is(err, gorm.ErrRecordNotFound) {
		s.loginFailures.Fail(attempt)
		return usermodel.TokenPair{}, authsvciface.ErrWrongLogin
	}
	if err != nil {
		return usermodel.TokenPair{}, err
	}
	if err := bcrypt.CompareHashAndPassword([]byte(user.Password), []byte(password)); err != nil {
		s.loginFailures.Fail(attempt)
		return usermodel.TokenPair{}, authsvciface.ErrWrongLogin
	}

	pair, err := s.openSession(user)
	if err != nil {
		return usermodel.TokenPair{}, err
	}
	s.sendLoginAlert(user.Email, meta)
	return pair, nil
}

func (s *AuthService) openSession(user *usermodel.User) (usermodel.TokenPair, error) {
	sid := uuid.NewString()
	ctx := context.Background()
	dur := sessionDuration()
	if err := s.cache.Set(ctx, sessionKey(sid), user.UserID, dur); err != nil {
		return usermodel.TokenPair{}, fmt.Errorf("create session: %w", err)
	}
	_ = s.cache.SAdd(ctx, userSessionsKey(user.UserID), sid, dur)
	return generateTokenPair(user, sid)
}

// sendLoginAlert queues an informational "new sign-in" email. Best-effort: a
// failure here never blocks a successful login. Notify-only — no revoke links,
// because webmail link-scanners prefetch them and would kill the fresh session.
func (s *AuthService) sendLoginAlert(email string, meta authsvciface.LoginMeta) {
	device := meta.UserAgent
	if strings.TrimSpace(device) == "" {
		device = "Unknown device"
	}
	ip := meta.IP
	if strings.TrimSpace(ip) == "" {
		ip = "Unknown"
	}

	if err := s.emailService.SendLoginAlert(email, device, ip); err != nil {
		log.Printf("login alert: failed to queue email: %v", err)
	}
}

func (s *AuthService) RefreshToken(ctx context.Context, sid string) (usermodel.TokenPair, error) {
	if sid == "" {
		return usermodel.TokenPair{}, errors.New("sid is required")
	}

	// Idempotent response cache — spam within window returns same pair.
	var cached usermodel.TokenPair
	if err := s.cache.Get(ctx, refreshResultKey(sid), &cached); err == nil {
		return cached, nil
	}

	if err := s.refreshLimiter.Allow(sid); err != nil {
		return usermodel.TokenPair{}, authsvciface.ErrRefreshRateLimited
	}

	var userID uint
	if err := s.cache.Get(ctx, sessionKey(sid), &userID); err != nil {
		if s.cache.Miss(err) {
			return usermodel.TokenPair{}, authsvciface.ErrSessionRevoked
		}
		return usermodel.TokenPair{}, authsvciface.ErrSessionTransient
	}

	user, err := s.userRepo.FindByID(userID)
	if errors.Is(err, gorm.ErrRecordNotFound) {
		return usermodel.TokenPair{}, authsvciface.ErrSessionRevoked
	}
	if err != nil {
		// Signing out would be wrong here: the account exists, the database did not answer.
		log.Printf("refresh: %v", err)
		return usermodel.TokenPair{}, authsvciface.ErrSessionTransient
	}

	dur := sessionDuration()
	if err := s.cache.Set(ctx, sessionKey(sid), userID, dur); err != nil {
		return usermodel.TokenPair{}, authsvciface.ErrSessionTransient
	}
	_ = s.cache.SAdd(ctx, userSessionsKey(userID), sid, dur)

	pair, err := generateTokenPair(user, sid)
	if err != nil {
		return usermodel.TokenPair{}, err
	}

	_ = s.cache.Set(ctx, refreshResultKey(sid), pair, refreshResultTTL)
	return pair, nil
}

func (s *AuthService) Logout(ctx context.Context, sid string) error {
	if sid == "" {
		return errors.New("invalid session")
	}
	var userID uint
	if err := s.cache.Get(ctx, sessionKey(sid), &userID); err == nil {
		_ = s.cache.SRem(ctx, userSessionsKey(userID), sid)
	}
	_ = s.cache.Delete(ctx, refreshResultKey(sid))
	s.hub.EndSessions(sid)
	return s.cache.Delete(ctx, sessionKey(sid))
}

func generateTokenPair(user *usermodel.User, sid string) (usermodel.TokenPair, error) {
	secret := jwtSecret()
	now := time.Now()
	accessExp := now.Add(accessTokenDuration())

	accessToken, err := signToken(jwt.MapClaims{
		"kind":      string(kindAccess),
		"sid":       sid,
		"user_id":   user.UserID,
		"username":  user.UserName,
		"email":     user.Email,
		"role_id":   user.RoleID,
		"role_name": user.Role.Name,
		"exp":       accessExp.Unix(),
	}, secret)
	if err != nil {
		return usermodel.TokenPair{}, err
	}

	return usermodel.TokenPair{
		AccessToken:          accessToken,
		SID:                  sid,
		AccessTokenExpiresAt: accessExp,
	}, nil
}

func parseToken(tokenStr string, expected tokenKind) (jwt.MapClaims, error) {
	secret := jwtSecret()
	token, err := jwt.Parse(tokenStr, func(t *jwt.Token) (any, error) {
		if t.Method.Alg() != jwt.SigningMethodHS256.Alg() {
			return nil, errors.New("unexpected signing method")
		}
		return []byte(secret), nil
	})
	if err != nil || !token.Valid {
		return nil, errors.New("invalid token")
	}

	claims, ok := token.Claims.(jwt.MapClaims)
	if !ok {
		return nil, errors.New("invalid claims")
	}

	if kind, _ := claims["kind"].(string); tokenKind(kind) != expected {
		return nil, errors.New("wrong token type")
	}

	return claims, nil
}

func signToken(claims jwt.MapClaims, secret string) (string, error) {
	return jwt.NewWithClaims(jwt.SigningMethodHS256, claims).SignedString([]byte(secret))
}

func jwtSecret() string {
	s := os.Getenv("JWT_SECRET")
	if s == "" {
		log.Fatal("JWT_SECRET is required")
	}
	return s
}
