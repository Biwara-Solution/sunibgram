package middleware

import (
	"context"
	"errors"
	"log"
	"os"
	"strconv"
	"strings"
	"time"

	"github.com/gofiber/fiber/v2"
	"github.com/golang-jwt/jwt/v5"

	rolemodel "github.com/sunibgram/domain/model/role"
	sessionrepoiface "github.com/sunibgram/domain/repository/session"
	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/infrastructure/ratelimit"
)

const (
	claimKindAccess = "access"
	LocalClaims     = "claims"
	expectedIssuer  = "sunibgram-api"
	uploadsPerDay   = 1 << 30 // bytes of one person
)

var (
	sessions        sessionrepoiface.ISessionRepository
	cachedJWTSecret []byte
	writeLimiter    *ratelimit.RateLimiter
	uploadLimiter   *ratelimit.RateLimiter
)

func Init(c *cache.Cache, s sessionrepoiface.ISessionRepository) {
	sessions = s
	writeLimiter = ratelimit.New(c, "user_write", 240, time.Minute)
	uploadLimiter = ratelimit.New(c, "user_upload", uploadsPerDay, 24*time.Hour)
	secret := os.Getenv("JWT_SECRET")
	if secret == "" {
		log.Fatal("JWT_SECRET is required")
	}
	cachedJWTSecret = []byte(secret)
}

func Auth() fiber.Handler {
	return func(c *fiber.Ctx) error {
		header := c.Get("Authorization")
		if !strings.HasPrefix(header, "Bearer ") {
			return c.Status(fiber.StatusUnauthorized).JSON(fiber.Map{"message": "missing or invalid Authorization header"})
		}

		tokenStr := strings.TrimPrefix(header, "Bearer ")
		claims, err := ParseAccessToken(tokenStr)
		if err != nil {
			return c.Status(fiber.StatusUnauthorized).JSON(fiber.Map{"message": err.Error()})
		}

		sid, _ := claims["sid"].(string)
		if err := signedIn(c.UserContext(), sid); errors.Is(err, sessionrepoiface.ErrNone) {
			return c.Status(fiber.StatusUnauthorized).JSON(fiber.Map{"message": err.Error()})
		} else if err != nil {
			// The app signs people out for 401, and nobody knows here whether they are.
			log.Printf("auth: session not checked: %v", err)
			return c.Status(fiber.StatusServiceUnavailable).JSON(fiber.Map{"message": "try again in a moment"})
		}

		if c.Method() != fiber.MethodGet && writeLimiter != nil {
			uid, _ := claims["user_id"].(float64)
			if err := writeLimiter.Allow(strconv.Itoa(int(uid))); err != nil {
				return TooManyRequests(c, err)
			}
			if strings.HasPrefix(c.Get(fiber.HeaderContentType), fiber.MIMEMultipartForm) {
				if err := uploadLimiter.AllowN(strconv.Itoa(int(uid)), c.Request().Header.ContentLength()); err != nil {
					return TooManyRequests(c, err)
				}
			}
		}

		c.Locals(LocalClaims, claims)
		return c.Next()
	}
}

func signedIn(ctx context.Context, sessionID string) error {
	if sessionID == "" {
		return sessionrepoiface.ErrNone
	}
	_, err := sessions.Find(ctx, sessionID)
	return err
}

// SignedOut is false when the database does not answer: then nobody knows.
func SignedOut(ctx context.Context, sessionID string) bool {
	return errors.Is(signedIn(ctx, sessionID), sessionrepoiface.ErrNone)
}

// AdminOnly also writes down every change that an admin makes.
func AdminOnly() fiber.Handler {
	return func(c *fiber.Ctx) error {
		claims, ok := c.Locals(LocalClaims).(jwt.MapClaims)
		if !ok {
			return c.Status(fiber.StatusUnauthorized).JSON(fiber.Map{"message": "unauthorized"})
		}

		roleName, _ := claims["role_name"].(string)
		if roleName != rolemodel.RoleAdmin {
			return c.Status(fiber.StatusForbidden).JSON(fiber.Map{"message": "admin access required"})
		}

		err := c.Next()
		if status := c.Response().StatusCode(); err == nil && c.Method() != fiber.MethodGet && status < 400 {
			log.Printf("AUDIT %s %s admin_id=%.0f ip=%s", c.Method(), c.Path(), claims["user_id"], ClientIP(c))
		}
		return err
	}
}

// ParseAccessToken checks the signature, expiry, kind and issuer of an access token.
func ParseAccessToken(tokenStr string) (jwt.MapClaims, error) {
	token, err := jwt.Parse(tokenStr, func(t *jwt.Token) (any, error) {
		if t.Method.Alg() != jwt.SigningMethodHS256.Alg() {
			return nil, errors.New("unexpected signing method")
		}
		return cachedJWTSecret, nil
	})
	if err != nil || !token.Valid {
		return nil, errors.New("invalid or expired token")
	}

	claims, ok := token.Claims.(jwt.MapClaims)
	if !ok {
		return nil, errors.New("invalid token claims")
	}

	if kind, _ := claims["kind"].(string); kind != claimKindAccess {
		return nil, errors.New("wrong token type")
	}

	if iss, _ := claims["iss"].(string); iss != "" && iss != expectedIssuer {
		return nil, errors.New("invalid token issuer")
	}

	return claims, nil
}
