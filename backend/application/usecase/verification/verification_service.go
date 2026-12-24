package verificationuc

import (
	"crypto/hmac"
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"fmt"
	"log"
	"math/big"
	"os"
	"strconv"
	"strings"
	"time"

	"golang.org/x/crypto/bcrypt"

	verificationcodemodel "github.com/sunibgram/domain/model/verification_code"
	userrepoiface "github.com/sunibgram/domain/repository/user"
	verificationrepoiface "github.com/sunibgram/domain/repository/verification"
	emailsvciface "github.com/sunibgram/domain/service/email"
	verificationsvciface "github.com/sunibgram/domain/service/verification"
	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/infrastructure/ratelimit"
)

const otpHashV2Prefix = "v2:"

// otpHMACSecret resolves the HMAC key for OTP hashing. Prefers a dedicated
// OTP_HMAC_SECRET; falls back to JWT_SECRET to avoid forcing a new env var on
// deployers. Last-resort literal matches the existing JWT fallback pattern so
// no environment becomes unbootable; rotate by setting OTP_HMAC_SECRET.
func otpHMACSecret() []byte {
	if s := strings.TrimSpace(os.Getenv("OTP_HMAC_SECRET")); s != "" {
		return []byte(s)
	}
	if s := strings.TrimSpace(os.Getenv("JWT_SECRET")); s != "" {
		return []byte(s)
	}
	log.Fatal("OTP_HMAC_SECRET or JWT_SECRET is required")
	return nil
}

// hashOTP returns a versioned HMAC-SHA256 hash of the plaintext code. The
// "v2:" prefix discriminates from legacy bcrypt hashes ("$2a$...") still
// present in the verification_codes table from before this migration. Bcrypt
// rows drain naturally via the 10-minute OTP TTL.
func hashOTP(plain string) string {
	h := hmac.New(sha256.New, otpHMACSecret())
	h.Write([]byte(plain))
	return otpHashV2Prefix + hex.EncodeToString(h.Sum(nil))
}

// VerifyOTPHash dispatches by hash prefix: v2 → HMAC compare in constant
// time; anything else → bcrypt compare (legacy in-flight codes). Exported so
// the auth service can verify login OTPs without duplicating the dispatch.
func VerifyOTPHash(stored, plain string) bool {
	if strings.HasPrefix(stored, otpHashV2Prefix) {
		want, err := hex.DecodeString(strings.TrimPrefix(stored, otpHashV2Prefix))
		if err != nil {
			return false
		}
		h := hmac.New(sha256.New, otpHMACSecret())
		h.Write([]byte(plain))
		return hmac.Equal(want, h.Sum(nil))
	}
	return bcrypt.CompareHashAndPassword([]byte(stored), []byte(plain)) == nil
}

type VerificationService struct {
	verificationRepo verificationrepoiface.IVerificationRepository
	userRepo         userrepoiface.IUserRepository
	emailService     emailsvciface.IEmailService
	sendLimiter      *ratelimit.RateLimiter
	verifyLimiter    *ratelimit.RateLimiter
	dayLimiter       *ratelimit.RateLimiter
}

func NewVerificationService(
	verificationRepo verificationrepoiface.IVerificationRepository,
	userRepo userrepoiface.IUserRepository,
	emailService emailsvciface.IEmailService,
	c *cache.Cache,
) verificationsvciface.IVerificationService {
	// All codes together, so that one visitor cannot use up the mailbox. Google stops at 2000 emails a day.
	perDay, err := strconv.Atoi(os.Getenv("CODES_PER_DAY"))
	if err != nil || perDay <= 0 {
		perDay = 1800
	}
	return &VerificationService{
		verificationRepo: verificationRepo,
		userRepo:         userRepo,
		emailService:     emailService,
		sendLimiter:      ratelimit.New(c, "verification_send", 3, 10*time.Minute),
		verifyLimiter:    ratelimit.New(c, "verification_verify", 3, 10*time.Minute),
		dayLimiter:       ratelimit.New(c, "verification_day", perDay, 24*time.Hour),
	}
}

func (s *VerificationService) SendCode(email string, t verificationcodemodel.VerificationType) error {
	if err := verificationcodemodel.ValidateVerificationEmail(email); err != nil {
		return err
	}
	if err := verificationcodemodel.ValidateVerificationType(t); err != nil {
		return err
	}

	exists, err := s.userRepo.ExistsByEmail(email)
	if err != nil {
		return err
	}
	switch t {
	case verificationcodemodel.VerificationTypeRegister:
		if exists {
			return errors.New("email already registered")
		}
	case verificationcodemodel.VerificationTypeForgotPassword, verificationcodemodel.VerificationTypeChangePassword:
		if !exists {
			return errors.New("email not found")
		}
	}

	rateLimitKey := string(t) + ":" + email
	if err := s.sendLimiter.Allow(rateLimitKey); err != nil {
		return err
	}

	if err := s.dayLimiter.Allow("all"); err != nil {
		log.Printf("no more codes today: %v", err)
		return err
	}

	_ = s.verificationRepo.DeleteByEmailAndType(email, t)

	n, err := rand.Int(rand.Reader, big.NewInt(1000000))
	if err != nil {
		return err
	}
	plain := fmt.Sprintf("%06d", n.Int64())
	record := &verificationcodemodel.VerificationCode{
		Email:     email,
		Code:      hashOTP(plain),
		Type:      t,
		ExpiresAt: time.Now().Add(10 * time.Minute),
	}
	if err := s.verificationRepo.Save(record); err != nil {
		return err
	}

	switch t {
	case verificationcodemodel.VerificationTypeRegister:
		return s.emailService.SendWelcomeOTP(email, plain)
	case verificationcodemodel.VerificationTypeForgotPassword:
		return s.emailService.SendPasswordResetOTP(email, plain)
	case verificationcodemodel.VerificationTypeChangePassword:
		return s.emailService.SendChangePasswordOTP(email, plain)
	default:
		return errors.New("unsupported verification type")
	}
}

func (s *VerificationService) VerifyCode(email, code string, t verificationcodemodel.VerificationType) error {
	if err := verificationcodemodel.ValidateVerificationType(t); err != nil {
		return err
	}

	rateLimitKey := string(t) + ":" + email
	if err := s.verifyLimiter.Allow(rateLimitKey); err != nil {
		return err
	}

	record, err := s.verificationRepo.FindLatestByEmailAndType(email, t)
	if err != nil {
		return errors.New("invalid or expired code")
	}

	if time.Now().After(record.ExpiresAt) {
		return errors.New("code has expired")
	}

	if !VerifyOTPHash(record.Code, code) {
		return errors.New("invalid code")
	}

	return s.verificationRepo.MarkUsed(record.ID)
}

// otpRetentionWindow keeps rows for one week past their expiry so support can
// audit recent OTP send/verify activity if needed. Anything older is purged.
const otpRetentionWindow = 7 * 24 * time.Hour

// PurgeExpiredCodes deletes verification rows whose expires_at fell more than
// otpRetentionWindow in the past. Safe to call repeatedly; idempotent.
func (s *VerificationService) PurgeExpiredCodes() (int64, error) {
	cutoff := time.Now().Add(-otpRetentionWindow)
	return s.verificationRepo.PurgeExpiredOlderThan(cutoff)
}
