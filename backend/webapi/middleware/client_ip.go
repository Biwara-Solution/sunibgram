package middleware

import (
	"log"
	"net/netip"
	"os"
	"strings"
	"sync"

	"github.com/gofiber/fiber/v2"
)

var proxyNetworks = sync.OnceValue(func() []netip.Prefix {
	var out []netip.Prefix
	for _, raw := range strings.Split(os.Getenv("TRUSTED_PROXIES"), ",") {
		raw = strings.TrimSpace(raw)
		if prefix, err := netip.ParsePrefix(raw); err == nil {
			out = append(out, prefix)
		} else if addr, err := netip.ParseAddr(raw); err == nil {
			out = append(out, netip.PrefixFrom(addr, addr.BitLen()))
		} else if raw != "" {
			log.Printf("TRUSTED_PROXIES: %q is not an address and is skipped, so visitors behind it count as one", raw)
		}
	}
	return out
})

// ClientIP returns the visitor's address. Behind trusted proxies it is the last address in
// X-Forwarded-For that is not one of ours; earlier ones are typed by the client and can be fake.
func ClientIP(c *fiber.Ctx) string {
	return clientIP(c.Context().RemoteIP().String(), c.Get(fiber.HeaderXForwardedFor), proxyNetworks())
}

func clientIP(remote, forwarded string, proxies []netip.Prefix) string {
	ours := func(value string) bool {
		addr, err := netip.ParseAddr(value)
		if err != nil {
			return false
		}
		for _, prefix := range proxies {
			if prefix.Contains(addr.Unmap()) {
				return true
			}
		}
		return false
	}
	if !ours(remote) {
		return remote
	}
	hops := strings.Split(forwarded, ",")
	for i := len(hops) - 1; i >= 0; i-- {
		hop := strings.TrimSpace(hops[i])
		if _, err := netip.ParseAddr(hop); err != nil {
			break
		}
		if !ours(hop) {
			return hop
		}
	}
	return remote
}
