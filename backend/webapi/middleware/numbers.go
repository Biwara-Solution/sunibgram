package middleware

import (
	"context"
	"errors"
	"fmt"
	"log"
	"sync"
	"time"

	"github.com/gofiber/fiber/v2"
)

var limits = [...]time.Duration{10, 25, 50, 100, 200, 300, 500, 1000, 3000, 10000} // milliseconds

type routeNumbers struct {
	requests int
	total    time.Duration
}

// Numbers counts requests and writes one line per minute to the log.
type Numbers struct {
	mu       sync.Mutex
	requests int
	failed   int
	within   [len(limits) + 1]int
	routes   map[string]routeNumbers
}

func NewNumbers() *Numbers {
	return &Numbers{routes: map[string]routeNumbers{}}
}

func (n *Numbers) Count(c *fiber.Ctx) error {
	start := time.Now()
	err := c.Next()
	status := c.Response().StatusCode()
	if err != nil {
		status = fiber.StatusInternalServerError
		var known *fiber.Error
		if errors.As(err, &known) {
			status = known.Code
		}
	}
	n.add(c.Method()+" "+c.Route().Path, status, time.Since(start))
	return err
}

func (n *Numbers) add(route string, status int, took time.Duration) {
	slot := 0
	for slot < len(limits) && took > limits[slot]*time.Millisecond {
		slot++
	}
	n.mu.Lock()
	defer n.mu.Unlock()
	n.requests++
	if status >= 500 {
		n.failed++
	}
	n.within[slot]++
	r := n.routes[route]
	r.requests++
	r.total += took
	n.routes[route] = r
}

// line describes the requests since the last call, or is empty when there were none.
func (n *Numbers) line() string {
	n.mu.Lock()
	defer n.mu.Unlock()
	if n.requests == 0 {
		return ""
	}
	seen, speed := 0, fmt.Sprintf("over %d", limits[len(limits)-1])
	for i, limit := range limits {
		if seen += n.within[i]; seen*100 >= n.requests*95 {
			speed = fmt.Sprintf("within %d", limit)
			break
		}
	}
	var busiest string
	for route, r := range n.routes {
		if busiest == "" || r.total > n.routes[busiest].total {
			busiest = route
		}
	}
	b := n.routes[busiest]
	line := fmt.Sprintf("last minute: %d requests, %d failed, 95 of 100 %s ms, most time in %s (%d times, %d ms each)",
		n.requests, n.failed, speed, busiest, b.requests, b.total.Milliseconds()/int64(b.requests))
	n.requests, n.failed, n.within = 0, 0, [len(limits) + 1]int{}
	clear(n.routes)
	return line
}

// Log runs until ctx ends. more adds what the requests do not show, such as the cache.
func (n *Numbers) Log(ctx context.Context, more func() string) {
	ticker := time.NewTicker(time.Minute)
	defer ticker.Stop()
	for {
		select {
		case <-ctx.Done():
			return
		case <-ticker.C:
			if line := n.line(); line != "" {
				log.Print(line + "; " + more())
			}
		}
	}
}
