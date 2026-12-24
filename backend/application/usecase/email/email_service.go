package emailuc

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"html"
	"log"
	"runtime/debug"
	"time"

	emailsvciface "github.com/sunibgram/domain/service/email"
	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/infrastructure/email"
)

const (
	// Codes go first: people wait for them, and they stop working after ten minutes.
	codeQueueKey  = "email:codes"
	emailQueueKey = "email:queue"
	laterQueueKey = "email:later"
	codeLife      = 10 * time.Minute
	// An outage or a used-up daily limit of the mailbox passes. Codes are of no use by then.
	otherLife = 3 * 24 * time.Hour
	// About ten minutes in all.
	emailMaxTries = 24
	emailMaxPause = 30 * time.Second
)

// loginLogoSVG is the Sunibgram bolt mark (from frontend/components/ui/Logo.tsx)
// flattened to a plain inline SVG. Rendered in supporting mail clients
// (Apple Mail etc.); Gmail strips inline SVG, leaving the wordmark as fallback.
const loginLogoSVG = `<svg width="24" height="24" viewBox="0 0 384 512" fill="#0f1419" style="display:block"><path d="M236 0 L40 300 L190 300 L150 512 L344 224 L190 224 Z"/></svg>`

type emailJob struct {
	To      string `json:"to"`
	Subject string `json:"subject"`
	Body    string `json:"body"`
	Tries   int    `json:"tries,omitempty"`
	// Since is empty for a code.
	Since time.Time `json:"since,omitzero"`
	// Until is when the email is of no use any more.
	Until time.Time `json:"until,omitzero"`
}

type EmailService struct {
	client *email.SMTPClient
	cache  *cache.Cache
}

func NewEmailService(client *email.SMTPClient, redisCache *cache.Cache) emailsvciface.IEmailService {
	return &EmailService{client: client, cache: redisCache}
}

func (s *EmailService) QueueMail(ctx context.Context, to, subject, body string) error {
	return s.cache.RPush(ctx, emailQueueKey, emailJob{To: to, Subject: subject, Body: body, Since: time.Now()})
}

func (s *EmailService) queueCode(to, subject, body string) error {
	return s.cache.RPush(context.Background(), codeQueueKey, emailJob{To: to, Subject: subject, Body: body, Until: time.Now().Add(codeLife)})
}

func (s *EmailService) Waiting(ctx context.Context) (int64, error) {
	return s.cache.Length(ctx, codeQueueKey, emailQueueKey, laterQueueKey)
}

// RetryLater tries again what could not be sent.
func (s *EmailService) RetryLater(ctx context.Context) error {
	return s.cache.MoveAll(ctx, laterQueueKey, emailQueueKey)
}

// StartWorker sends emails until ctx ends.
func (s *EmailService) StartWorker(ctx context.Context) {
	defer func() {
		if p := recover(); p != nil {
			log.Printf("email worker panic: %v\n%s", p, debug.Stack())
			s.StartWorker(ctx) // without this one email at a time less, until nothing is sent
		}
	}()
	for ctx.Err() == nil {
		// A short wait, not cancelled half way: an email taken from the queue would be lost.
		payload, err := s.cache.BLPop(context.WithoutCancel(ctx), 2*time.Second, codeQueueKey, emailQueueKey)
		if err != nil {
			if s.cache.Miss(err) {
				continue
			}
			log.Printf("email worker dequeue error: %v", err)
			time.Sleep(time.Second)
			continue
		}

		var job emailJob
		if err := json.Unmarshal([]byte(payload), &job); err != nil {
			log.Printf("email worker decode error: %v", err)
			continue
		}
		if !job.Until.IsZero() && time.Now().After(job.Until) {
			log.Printf("email not sent in time: %q", job.Subject)
			continue
		}
		if err := s.client.SendMail(job.To, job.Subject, job.Body); err != nil {
			job.Tries++
			log.Printf("email worker send error try=%d: %v", job.Tries, err)
			late := job.Tries >= emailMaxTries
			if errors.Is(err, email.ErrNoSuchPerson) || late && time.Since(job.Since) > otherLife {
				log.Printf("email given up: %q", job.Subject)
				continue
			}
			if late {
				job.Tries = 0
				if err := s.cache.RPush(context.WithoutCancel(ctx), laterQueueKey, job); err != nil {
					log.Printf("email worker requeue error: %v", err)
				}
				continue
			}
			// Back in the queue after a pause that doubles: 2, 4, 8, 16, then 30 seconds.
			select {
			case <-ctx.Done():
			case <-time.After(min(time.Second<<job.Tries, emailMaxPause)):
			}
			queue := emailQueueKey
			if !job.Until.IsZero() {
				queue = codeQueueKey
			}
			if err := s.cache.RPush(context.WithoutCancel(ctx), queue, job); err != nil {
				log.Printf("email worker requeue error: %v", err)
			}
		}
	}
}

func (s *EmailService) SendWelcomeOTP(to, code string) error {
	subject := "Your Sunibgram code"
	body := fmt.Sprintf(`
		<div style="font-family:sans-serif;max-width:480px;margin:auto">
			<h2>Welcome to Sunibgram!</h2>
			<p>Use the code below to verify your email and complete registration. It expires in <strong>10 minutes</strong>.</p>
			<div style="font-size:32px;font-weight:bold;letter-spacing:8px;padding:16px;background:#f4f4f4;text-align:center;border-radius:8px">%s</div>
			<p style="color:#888;font-size:12px;margin-top:16px">If you didn't create an account, you can safely ignore this email.</p>
		</div>`, code)
	return s.queueCode(to, subject, body)
}

// SendLoginAlert notifies the account owner that a new sign-in just happened.
// Notify-only: it carries no action links. Destructive links here get prefetched
// by webmail/antivirus scanners, which would silently revoke the just-created
// session. If the sign-in is unrecognized, the owner resets their password (which
// revokes all sessions) via the app.
func (s *EmailService) SendLoginAlert(to, device, ip string) error {
	subject := "New sign-in to your Sunibgram account"
	const font = "-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,Helvetica,Arial,sans-serif"
	body := fmt.Sprintf(`
		<table role="presentation" width="100%%" cellpadding="0" cellspacing="0" style="background:#ffffff;margin:0;padding:24px 0">
		<tr><td align="center">
		<table role="presentation" width="480" cellpadding="0" cellspacing="0" style="max-width:480px;width:100%%;background:#ffffff;border:1px solid #eff3f4;border-radius:16px">
		<tr><td style="padding:32px 32px 28px 32px;font-family:%[1]s">
			<table role="presentation" cellpadding="0" cellspacing="0" style="margin-bottom:24px"><tr>
				<td style="vertical-align:middle;padding-right:8px;line-height:0;color:#0f1419">%[4]s</td>
				<td style="vertical-align:middle;font-size:20px;font-weight:800;color:#0f1419;letter-spacing:-0.02em">Sunibgram</td>
			</tr></table>
			<div style="font-size:23px;font-weight:800;color:#0f1419;letter-spacing:-0.02em;line-height:1.3;margin-bottom:8px">New sign-in detected</div>
			<p style="font-size:15px;color:#536471;line-height:1.5;margin:0 0 20px 0">Someone just signed in to your Sunibgram account. If this was you, no action is needed.</p>
			<table role="presentation" width="100%%" cellpadding="0" cellspacing="0" style="background:#f7f9f9;border-radius:12px;margin:0 0 24px 0">
			<tr><td style="padding:14px 16px;font-family:%[1]s;font-size:14px;color:#0f1419;line-height:1.6">
				<span style="color:#536471">Device</span><br>%[2]s<br>
				<span style="color:#536471">IP address</span><br>%[3]s
			</td></tr></table>
			<p style="font-size:13px;color:#536471;line-height:1.5;margin:0">If you don't recognize this sign-in, <strong style="color:#0f1419">reset your password</strong> from the Sunibgram app to secure your account and sign out every device.</p>
		</td></tr></table>
		</td></tr></table>`, font, html.EscapeString(device), html.EscapeString(ip), loginLogoSVG)
	return s.QueueMail(context.Background(), to, subject, body)
}

func (s *EmailService) SendPasswordResetOTP(to, code string) error {
	subject := "Your password reset code"
	body := fmt.Sprintf(`
		<div style="font-family:sans-serif;max-width:480px;margin:auto">
			<h2>Password Reset</h2>
			<p>Use the code below to reset your password. It expires in <strong>10 minutes</strong>.</p>
			<div style="font-size:32px;font-weight:bold;letter-spacing:8px;padding:16px;background:#f4f4f4;text-align:center;border-radius:8px">%s</div>
			<p style="color:#888;font-size:12px;margin-top:16px">If you didn't request a password reset, you can safely ignore this email.</p>
		</div>`, code)
	return s.queueCode(to, subject, body)
}

func (s *EmailService) SendChangePasswordOTP(to, code string) error {
	subject := "Your password change code"
	body := fmt.Sprintf(`
		<div style="font-family:sans-serif;max-width:480px;margin:auto">
			<h2>Confirm Password Change</h2>
			<p>Use the code below to change your password. It expires in <strong>10 minutes</strong>.</p>
			<div style="font-size:32px;font-weight:bold;letter-spacing:8px;padding:16px;background:#f4f4f4;text-align:center;border-radius:8px">%s</div>
			<p style="color:#888;font-size:12px;margin-top:16px">If you didn't request a password change, please secure your account immediately.</p>
		</div>`, code)
	return s.queueCode(to, subject, body)
}

func (s *EmailService) SendAccountDeletion(to string, at time.Time) error {
	day := at.In(time.FixedZone("WIB", 7*60*60)).Format("2 January 2006")
	body := fmt.Sprintf(`
		<div style="font-family:sans-serif;max-width:480px;margin:auto">
			<h2>Your account will be deleted</h2>
			<p>Nobody can see your Sunibgram account now. On <strong>%s</strong> we delete it for good, with your posts, messages and photos.</p>
			<p>Do you want to keep it? Log in before that day.</p>
			<p style="color:#888;font-size:12px;margin-top:16px">Was this not you? Reset your password, then log in.</p>
		</div>`, day)
	return s.QueueMail(context.Background(), to, "Your Sunibgram account will be deleted", body)
}

// SendAccountDeleted tells the owner that the data is gone. The privacy law (UU 27/2022, article 45) asks for it.
func (s *EmailService) SendAccountDeleted(to string) error {
	return s.QueueMail(context.Background(), to, "Your Sunibgram account is deleted", `
		<div style="font-family:sans-serif;max-width:480px;margin:auto">
			<h2>Your account is deleted</h2>
			<p>Your Sunibgram account is gone, with your posts, messages and photos. This cannot be undone.</p>
			<p>You can create a new account with this email address.</p>
		</div>`)
}

func (s *EmailService) SendAccountClosed(to, reason string) error {
	return s.QueueMail(context.Background(), to, "Your Sunibgram account is closed", fmt.Sprintf(`
		<div style="font-family:sans-serif;max-width:480px;margin:auto">
			<h2>Your account is closed</h2>
			<p>An admin closed your Sunibgram account because it broke our rules. Nobody can see it now, and you cannot log in.</p>
			<p style="padding:16px;background:#f4f4f4;border-radius:8px;white-space:pre-line">%s</p>
			<p>Do you think this is wrong? Write to sunibgram@gmail.com from this address.</p>
		</div>`, html.EscapeString(reason)))
}
