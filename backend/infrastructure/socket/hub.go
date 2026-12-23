package socket

import (
	"context"
	"encoding/json"
	"log"
	"slices"
	"sync"

	"github.com/google/uuid"

	sockethubsvciface "github.com/sunibgram/domain/service/socket_hub"
	"github.com/sunibgram/infrastructure/cache"
)

const (
	channel = "live"
	// How far a slow connection may fall behind before it is closed. The app then connects again
	// and loads what it missed, so one bad phone never holds up the others.
	maxWaiting = 64
)

type connection struct {
	userID    uint
	sessionID string
	messages  chan []byte
}

// Hub knows the connections of this server. Every event also goes through Redis to the other
// servers. When Redis is down, people on the same server still get it.
type Hub struct {
	id    string
	cache *cache.Cache

	mu     sync.Mutex
	users  map[uint]map[*connection]struct{}
	closed bool
}

// signal is what servers send each other.
type signal struct {
	From        string          `json:"from"`
	UserIDs     []uint          `json:"users,omitempty"`
	Message     json.RawMessage `json:"message,omitempty"`
	EndSessions []string        `json:"end_sessions,omitempty"`
}

// NewHub closes every connection when ctx ends.
func NewHub(ctx context.Context, c *cache.Cache) sockethubsvciface.IHub {
	h := &Hub{id: uuid.NewString(), cache: c, users: make(map[uint]map[*connection]struct{})}
	go c.Subscribe(ctx, channel, func(data []byte) {
		var s signal
		if err := json.Unmarshal(data, &s); err != nil || s.From == h.id {
			return
		}
		h.apply(s)
	})
	context.AfterFunc(ctx, h.closeAll)
	return h
}

func (h *Hub) Connect(userID uint, sessionID string) (<-chan []byte, func()) {
	c := &connection{userID: userID, sessionID: sessionID, messages: make(chan []byte, maxWaiting)}
	h.mu.Lock()
	defer h.mu.Unlock()
	if h.closed {
		close(c.messages)
		return c.messages, func() {}
	}
	if h.users[userID] == nil {
		h.users[userID] = make(map[*connection]struct{})
	}
	h.users[userID][c] = struct{}{}
	return c.messages, func() {
		h.mu.Lock()
		defer h.mu.Unlock()
		h.remove(c)
	}
}

func (h *Hub) Send(userIDs []uint, event string, payload any) {
	if len(userIDs) == 0 {
		return
	}
	message, err := json.Marshal(map[string]any{"event": event, "data": payload})
	if err != nil {
		log.Printf("live event %s not sent: %v", event, err)
		return
	}
	h.everywhere(signal{UserIDs: userIDs, Message: message})
}

func (h *Hub) EndSessions(sessionIDs ...string) {
	if len(sessionIDs) > 0 {
		h.everywhere(signal{EndSessions: sessionIDs})
	}
}

func (h *Hub) everywhere(s signal) {
	h.apply(s)
	s.From = h.id
	if err := h.cache.Publish(context.Background(), channel, s); err != nil {
		log.Printf("live event did not reach the other servers: %v", err)
	}
}

func (h *Hub) apply(s signal) {
	h.mu.Lock()
	defer h.mu.Unlock()
	for _, userID := range s.UserIDs {
		for c := range h.users[userID] {
			select {
			case c.messages <- s.Message:
			default:
				h.remove(c)
			}
		}
	}
	if len(s.EndSessions) == 0 {
		return
	}
	for _, connections := range h.users {
		for c := range connections {
			if slices.Contains(s.EndSessions, c.sessionID) {
				h.remove(c)
			}
		}
	}
}

func (h *Hub) closeAll() {
	h.mu.Lock()
	defer h.mu.Unlock()
	h.closed = true
	for _, connections := range h.users {
		for c := range connections {
			h.remove(c)
		}
	}
}

// remove needs the lock. It may run twice for one connection.
func (h *Hub) remove(c *connection) {
	if _, ok := h.users[c.userID][c]; !ok {
		return
	}
	close(c.messages)
	delete(h.users[c.userID], c)
	if len(h.users[c.userID]) == 0 {
		delete(h.users, c.userID)
	}
}
