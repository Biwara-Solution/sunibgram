package middleware

import (
	"net/netip"
	"testing"
)

func TestClientIPIgnoresFakeAddresses(t *testing.T) {
	proxies := []netip.Prefix{netip.MustParsePrefix("10.0.0.0/8")}
	cases := []struct{ name, remote, forwarded, want string }{
		{"direct visitor cannot pick an address", "203.0.113.9", "1.1.1.1", "203.0.113.9"},
		{"one proxy", "10.0.0.2", "203.0.113.9", "203.0.113.9"},
		{"fake address in front is ignored", "10.0.0.2", "1.1.1.1, 203.0.113.9", "203.0.113.9"},
		{"two proxies", "10.0.0.2", "203.0.113.9, 10.0.0.3", "203.0.113.9"},
		{"broken header", "10.0.0.2", "hello", "10.0.0.2"},
		{"no header", "10.0.0.2", "", "10.0.0.2"},
	}
	for _, tc := range cases {
		if got := clientIP(tc.remote, tc.forwarded, proxies); got != tc.want {
			t.Errorf("%s: got %s, want %s", tc.name, got, tc.want)
		}
	}
}
