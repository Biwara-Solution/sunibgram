package eventdto

import (
	"encoding/json"
	"testing"
	"time"
)

func TestEventTimeIsCampusTime(t *testing.T) {
	for _, text := range []string{"2027-01-08 18:30:00", "2027-01-08 18:30", "2027-01-08T18:30", "2027-01-08T11:30:00Z"} {
		got, err := ParseEventTime(text)
		if err != nil || !got.Equal(time.Date(2027, 1, 8, 11, 30, 0, 0, time.UTC)) {
			t.Errorf("%s: %v %v", text, got, err)
		}
		if out, _ := json.Marshal(EventTime{Time: got}); string(out) != `"2027-01-08 18:30:00"` {
			t.Errorf("%s is written as %s", text, out)
		}
	}
	if _, err := ParseEventTime("tomorrow"); err == nil || err.Error() != "invalid event time" {
		t.Errorf("got %v", err)
	}
}
