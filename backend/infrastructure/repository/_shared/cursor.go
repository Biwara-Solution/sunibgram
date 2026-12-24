package infrarepoShared

import (
	"errors"
	"fmt"
	"strconv"
	"strings"
	"time"
)

var ErrInvalidCursor = errors.New("invalid cursor")

// EncodeCursor names the last row of a page in a list that is newest first.
func EncodeCursor(at time.Time, id uint) string {
	return fmt.Sprintf("%d_%d", at.UnixMicro(), id)
}

func DecodeCursor(cursor string) (time.Time, uint, error) {
	at, id, _ := strings.Cut(cursor, "_")
	micros, err := strconv.ParseInt(at, 10, 64)
	if err != nil {
		return time.Time{}, 0, ErrInvalidCursor
	}
	rowID, err := strconv.ParseUint(id, 10, 63)
	if err != nil {
		return time.Time{}, 0, ErrInvalidCursor
	}
	return time.UnixMicro(micros), uint(rowID), nil
}
