package authuc

import (
	"context"
	"errors"
	"fmt"
	"log"
	"strings"
	"time"

	"golang.org/x/crypto/bcrypt"
	"gorm.io/gorm"

	"github.com/sunibgram/application/helper"
	notificationmodel "github.com/sunibgram/domain/model/notification"
	usermodel "github.com/sunibgram/domain/model/user"
)

// The Privacy and Help pages and the window in Settings say 30 days too.
const deletionWait = 30 * 24 * time.Hour

func (s *AuthService) RequestDeletion(ctx context.Context, email, password string) (time.Time, error) {
	attempt := "delete:" + email
	if err := s.codeFailures.Check(attempt); err != nil {
		return time.Time{}, err
	}
	user, err := s.userRepo.FindByEmail(email)
	if err != nil {
		return time.Time{}, err
	}
	if bcrypt.CompareHashAndPassword([]byte(user.Password), []byte(password)) != nil {
		s.codeFailures.Fail(attempt)
		return time.Time{}, errors.New("wrong password")
	}

	at := time.Now().Add(deletionWait)
	cancelled, err := s.userRepo.StartDeletion(user.UserID, at, func() error {
		return s.revokeSessions(ctx, user.UserID, "")
	})
	if err != nil {
		return time.Time{}, err
	}
	_ = s.revokeSessions(ctx, user.UserID, "")
	for _, eventID := range cancelled {
		helper.NotifyAboutEvent(s.notification, notificationmodel.TypeEventCancelled, eventID)
	}
	if err := s.emailService.SendAccountDeletion(user.Email, at); err != nil {
		log.Printf("account deletion: email not queued: %v", err)
	}
	return at, nil
}

func (s *AuthService) CloseAccount(ctx context.Context, adminID, userID uint, reason string) error {
	reason = strings.TrimSpace(reason)
	if err := usermodel.ValidateClosedReason(reason); err != nil {
		return err
	}
	user, err := s.userRepo.FindByID(userID)
	if errors.Is(err, gorm.ErrRecordNotFound) {
		return errors.New("user not found")
	}
	if err != nil {
		return err
	}
	cancelled, err := s.userRepo.CloseAccount(userID, adminID, reason, func() error {
		return s.revokeSessions(ctx, userID, "")
	})
	if err != nil {
		return err
	}
	// Again: somebody can log in up to the moment it closes.
	_ = s.revokeSessions(ctx, userID, "")
	for _, eventID := range cancelled {
		helper.NotifyAboutEvent(s.notification, notificationmodel.TypeEventCancelled, eventID)
	}
	if err := s.emailService.SendAccountClosed(user.Email, reason); err != nil {
		log.Printf("account closed: email not queued: %v", err)
	}
	return nil
}

func (s *AuthService) ReopenAccount(userID uint) error { return s.userRepo.ReopenAccount(userID) }

func (s *AuthService) DeleteDueAccounts(ctx context.Context) error {
	due, err := s.userRepo.DueForDeletion(ctx)
	if err != nil {
		return err
	}
	var failed []error
	for _, user := range due {
		if err := s.deleteAccount(ctx, user.UserID); err != nil {
			failed = append(failed, fmt.Errorf("account %d: %w", user.UserID, err))
			continue
		}
		if err := s.emailService.SendAccountDeleted(user.Email); err != nil {
			log.Printf("account deleted: email not queued: %v", err)
		}
	}
	return errors.Join(failed...)
}

// deleteAccount deletes the files first. When one stays, the account stays too and is tried again,
// so no file is left that nobody knows about.
func (s *AuthService) deleteAccount(ctx context.Context, userID uint) error {
	files, err := s.userRepo.StoredFiles(ctx, userID)
	if err != nil {
		return err
	}
	for _, name := range files {
		if err := s.storageUsecase.Delete(ctx, name); err != nil {
			return err
		}
	}
	return s.userRepo.DeleteAccount(ctx, userID)
}
