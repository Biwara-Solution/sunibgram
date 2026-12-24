package socket

import (
	"context"
	"encoding/json"
	"errors"
	"strconv"
	"strings"
	"time"

	"github.com/gofiber/contrib/websocket"
	"github.com/gofiber/fiber/v2"

	chatroomsvciface "github.com/sunibgram/domain/service/chat_room"
	sockethubsvciface "github.com/sunibgram/domain/service/socket_hub"
	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/infrastructure/ratelimit"
	"github.com/sunibgram/webapi/middleware"
)

var wsConnectLimiter *ratelimit.RateLimiter

// InitRateLimiter wires the per-person WS connect limiter at boot. Called from bootstrap.
func InitRateLimiter(c *cache.Cache) {
	wsConnectLimiter = ratelimit.New(c, "ws_connect", 30, time.Minute)
}

const (
	pingEvery    = 25 * time.Second
	answerWithin = 60 * time.Second // a connection that stays silent this long is gone
	writeWithin  = 10 * time.Second
	maxMessage   = 4096
	// Typing is the only thing the app sends, twice per burst.
	maxEvents   = 40
	eventsPer   = 10 * time.Second
	sessionAttr = "session_id"
	userAttr    = "user_id"
)

func Mount(app *fiber.App, hub sockethubsvciface.IHub, rooms chatroomsvciface.IChatRoomService, sessionCache *cache.Cache) {
	app.Use("/ws", func(c *fiber.Ctx) error {
		if !websocket.IsWebSocketUpgrade(c) {
			return fiber.ErrUpgradeRequired
		}

		userID, sessionID, err := authenticateSocket(c, sessionCache)
		if err != nil {
			return c.Status(fiber.StatusUnauthorized).JSON(fiber.Map{"message": err.Error()})
		}
		if err := wsConnectLimiter.Allow(strconv.Itoa(int(userID))); err != nil {
			return middleware.TooManyRequests(c, err)
		}
		c.Locals(userAttr, userID)
		c.Locals(sessionAttr, sessionID)
		// Echo the chosen subprotocol back so the browser handshake succeeds
		// when the client passed the JWT via Sec-WebSocket-Protocol.
		if proto, _ := subprotocolToken(c.Get("Sec-WebSocket-Protocol")); proto != "" {
			c.Set("Sec-WebSocket-Protocol", subprotocolName)
		}
		return c.Next()
	})

	app.Get("/ws", websocket.New(func(conn *websocket.Conn) {
		userID, _ := conn.Locals(userAttr).(uint)
		sessionID, _ := conn.Locals(sessionAttr).(string)
		messages, disconnect := hub.Connect(userID, sessionID)
		written := make(chan struct{})
		go func() {
			defer close(written)
			defer conn.Close() // ends the reading below
			write(conn, messages, func() bool { return !signedOut(sessionCache, sessionID) })
		}()
		read(conn, userID, hub, rooms)
		disconnect()
		<-written
	}))
}

// signedOut is false when Redis does not answer: then nobody knows.
func signedOut(sessionCache *cache.Cache, sessionID string) bool {
	if sessionID == "" || sessionCache == nil {
		return false
	}
	var userID uint
	err := sessionCache.Get(context.Background(), "session:"+sessionID, &userID)
	return err != nil && sessionCache.Miss(err)
}

func write(conn *websocket.Conn, messages <-chan []byte, stillOpen func() bool) {
	ping := time.NewTicker(pingEvery)
	defer ping.Stop()
	for {
		kind, data := websocket.PingMessage, []byte(nil)
		select {
		case message, open := <-messages:
			if !open {
				_ = conn.WriteControl(websocket.CloseMessage, nil, time.Now().Add(time.Second))
				return
			}
			kind, data = websocket.TextMessage, message
		case <-ping.C:
			// The word to close it can get lost on the way from another server.
			if !stillOpen() {
				return
			}
		}
		_ = conn.SetWriteDeadline(time.Now().Add(writeWithin))
		if err := conn.WriteMessage(kind, data); err != nil {
			return
		}
	}
}

func read(conn *websocket.Conn, userID uint, hub sockethubsvciface.IHub, rooms chatroomsvciface.IChatRoomService) {
	conn.SetReadLimit(maxMessage)
	stillThere := func(string) error { return conn.SetReadDeadline(time.Now().Add(answerWithin)) }
	_ = stillThere("")
	conn.SetPongHandler(stillThere)

	events, since := 0, time.Now()
	for {
		_, data, err := conn.ReadMessage()
		if err != nil {
			return
		}
		if time.Since(since) > eventsPer {
			events, since = 0, time.Now()
		}
		if events++; events > maxEvents {
			return
		}
		var input struct {
			Event  string `json:"event"`
			RoomID uint   `json:"room_id"`
		}
		if json.Unmarshal(data, &input) != nil || (input.Event != "typing:start" && input.Event != "typing:stop") {
			continue
		}
		hub.Send(rooms.TypingAudience(input.RoomID, userID), input.Event, map[string]uint{"room_id": input.RoomID, "user_id": userID})
	}
}

// subprotocolName is the WebSocket subprotocol the server announces to
// clients sending the access token via Sec-WebSocket-Protocol. The browser
// API only allows the subprotocol slot for arbitrary handshake-time strings,
// so clients send two values: ["sunibgram.access.v1", "<jwt>"]. Server picks
// the recognized one back, satisfying the RFC 6455 handshake.
const subprotocolName = "sunibgram.access.v1"

// subprotocolToken parses a Sec-WebSocket-Protocol header (comma-separated)
// and returns (selectedProtocol, token). Returns empty strings if the header
// does not advertise our subprotocol or no token follows it.
func subprotocolToken(header string) (string, string) {
	if header == "" {
		return "", ""
	}
	parts := strings.Split(header, ",")
	var sawProto bool
	for _, raw := range parts {
		p := strings.TrimSpace(raw)
		if p == subprotocolName {
			sawProto = true
			continue
		}
		if sawProto && p != "" {
			return subprotocolName, p
		}
	}
	return "", ""
}

func authenticateSocket(c *fiber.Ctx, sessionCache *cache.Cache) (uint, string, error) {
	tokenStr := bearerToken(c.Get("Authorization"))
	if tokenStr == "" {
		if _, token := subprotocolToken(c.Get("Sec-WebSocket-Protocol")); token != "" {
			tokenStr = token
		}
	}
	return validateToken(tokenStr, sessionCache)
}

func validateToken(tokenStr string, sessionCache *cache.Cache) (uint, string, error) {
	if tokenStr == "" {
		return 0, "", errors.New("missing token")
	}

	claims, err := middleware.ParseAccessToken(tokenStr)
	if err != nil {
		return 0, "", err
	}

	sid, _ := claims["sid"].(string)
	if signedOut(sessionCache, sid) {
		return 0, "", errors.New("session expired or revoked")
	}

	userID, ok := numericClaim(claims["user_id"])
	if !ok || userID == 0 {
		return 0, "", errors.New("invalid token claims")
	}
	return userID, sid, nil
}

func bearerToken(header string) string {
	if !strings.HasPrefix(header, "Bearer ") {
		return ""
	}
	return strings.TrimSpace(strings.TrimPrefix(header, "Bearer "))
}

func numericClaim(value any) (uint, bool) {
	switch v := value.(type) {
	case float64:
		if v <= 0 {
			return 0, false
		}
		return uint(v), true
	case int:
		if v <= 0 {
			return 0, false
		}
		return uint(v), true
	case uint:
		return v, v != 0
	default:
		return 0, false
	}
}
