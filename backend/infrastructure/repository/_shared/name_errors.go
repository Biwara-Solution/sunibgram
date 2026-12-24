package infrarepoShared

import (
	"errors"
	"strings"
)

// NameError turns the two refusals an admin can cause while editing a list into words: the name is
// taken, or something still points at the row that should be deleted.
func NameError(err error) error {
	switch {
	case err == nil:
		return nil
	case strings.Contains(err.Error(), "SQLSTATE 23505"):
		return errors.New("name is already used")
	case strings.Contains(err.Error(), "SQLSTATE 23503"), strings.Contains(err.Error(), "SQLSTATE 23001"):
		return errors.New("still in use")
	}
	return err
}
