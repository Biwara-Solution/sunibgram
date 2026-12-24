package email

import (
	"crypto/tls"
	"errors"
	"fmt"
	"net"
	"net/smtp"
	"net/textproto"
	"os"
	"strings"
	"sync"
	"time"
)

// ErrNoSuchPerson means that sending again will not help. Every other error can pass.
var ErrNoSuchPerson = errors.New("the mail server refuses this address")

type SMTPClient struct {
	host     string
	port     string
	username string
	password string

	mu   sync.Mutex
	pool []*pooledConn
}

type pooledConn struct {
	client *smtp.Client
	conn   net.Conn
	idleAt time.Time
}

const (
	smtpIdleTimeout = 60 * time.Second
	smtpDialTimeout = 10 * time.Second
	smtpSendTimeout = 30 * time.Second
)

func NewSMTPClient() *SMTPClient {
	return &SMTPClient{
		host:     strings.TrimSpace(os.Getenv("SMTP_HOST")),
		port:     strings.TrimSpace(os.Getenv("SMTP_PORT")),
		username: strings.TrimSpace(os.Getenv("SMTP_USERNAME")),
		password: strings.TrimSpace(os.Getenv("SMTP_PASSWORD")),
	}
}

func (c *SMTPClient) tlsConfig() *tls.Config {
	return &tls.Config{
		ServerName: c.host,
		MinVersion: tls.VersionTLS12,
	}
}

func (c *SMTPClient) dial() (*pooledConn, error) {
	addr := net.JoinHostPort(c.host, c.port)
	conn, err := net.DialTimeout("tcp", addr, smtpDialTimeout)
	if err != nil {
		return nil, fmt.Errorf("smtp dial: %w", err)
	}
	_ = conn.SetDeadline(time.Now().Add(smtpSendTimeout))
	client, err := smtp.NewClient(conn, c.host)
	if err != nil {
		conn.Close()
		return nil, fmt.Errorf("smtp client: %w", err)
	}
	if err := client.StartTLS(c.tlsConfig()); err != nil {
		client.Close()
		return nil, fmt.Errorf("smtp starttls: %w", err)
	}
	if err := client.Auth(smtp.PlainAuth("", c.username, c.password, c.host)); err != nil {
		client.Close()
		return nil, fmt.Errorf("smtp auth: %w", err)
	}
	return &pooledConn{client: client, conn: conn}, nil
}

// acquire takes an idle pooled client whose age is within smtpIdleTimeout, or
// dials a fresh one. Stale entries are closed and discarded.
func (c *SMTPClient) acquire() (*pooledConn, error) {
	c.mu.Lock()
	now := time.Now()
	for len(c.pool) > 0 {
		idx := len(c.pool) - 1
		pc := c.pool[idx]
		c.pool = c.pool[:idx]
		if now.Sub(pc.idleAt) > smtpIdleTimeout {
			pc.client.Close()
			continue
		}
		c.mu.Unlock()
		_ = pc.conn.SetDeadline(time.Now().Add(smtpSendTimeout))
		if err := pc.client.Reset(); err != nil {
			pc.client.Close()
			c.mu.Lock()
			continue
		}
		return pc, nil
	}
	c.mu.Unlock()
	return c.dial()
}

// release returns a healthy connection to the pool.
func (c *SMTPClient) release(pc *pooledConn) {
	pc.idleAt = time.Now()
	c.mu.Lock()
	c.pool = append(c.pool, pc)
	c.mu.Unlock()
}

func (c *SMTPClient) SendMail(to, subject, body string) error {
	msg := fmt.Sprintf(
		"From: %s\r\nTo: %s\r\nSubject: %s\r\nMIME-Version: 1.0\r\nContent-Type: text/html; charset=UTF-8\r\n\r\n%s",
		c.username, to, subject, body,
	)

	pc, err := c.acquire()
	if err != nil {
		return err
	}
	client := pc.client

	if err := client.Mail(c.username); err != nil {
		client.Close()
		return fmt.Errorf("smtp mail from: %w", err)
	}
	if err := client.Rcpt(to); err != nil {
		client.Close()
		// 5.4.5 is the sending limit of Google: that says nothing about this person.
		var reply *textproto.Error
		if errors.As(err, &reply) && reply.Code >= 500 && !strings.Contains(reply.Msg, "5.4.5") {
			return fmt.Errorf("%w: %w", ErrNoSuchPerson, err)
		}
		return fmt.Errorf("smtp rcpt to: %w", err)
	}
	w, err := client.Data()
	if err != nil {
		client.Close()
		return fmt.Errorf("smtp data: %w", err)
	}
	if _, err := fmt.Fprint(w, msg); err != nil {
		client.Close()
		return fmt.Errorf("smtp write: %w", err)
	}
	if err := w.Close(); err != nil {
		client.Close()
		return fmt.Errorf("smtp body close: %w", err)
	}

	c.release(pc)
	return nil
}
