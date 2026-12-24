package emailsvciface

import (
	"context"
	"time"
)

type IEmailService interface {
	QueueMail(ctx context.Context, to, subject, body string) error
	StartWorker(ctx context.Context)
	RetryLater(ctx context.Context) error
	// Waiting counts the emails that are not sent yet.
	Waiting(ctx context.Context) (int64, error)
	SendWelcomeOTP(to, code string) error
	SendPasswordResetOTP(to, code string) error
	SendLoginAlert(to, device, ip string) error
	SendChangePasswordOTP(to, code string) error
	SendAccountDeletion(to string, at time.Time) error
	SendAccountDeleted(to string) error
	SendAccountClosed(to, reason string) error
}
