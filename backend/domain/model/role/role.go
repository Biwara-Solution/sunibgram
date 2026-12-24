package rolemodel

import "time"

const (
	DefaultRoleName = "user"
	RoleAdmin       = "admin"
)

// IsBuiltIn is true for the two roles the code looks up by name.
func (r *Role) IsBuiltIn() bool {
	return r.Name == DefaultRoleName || r.Name == RoleAdmin
}

type Role struct {
	RoleID    uint   `gorm:"primaryKey;autoIncrement"`
	Name      string `gorm:"not null"`
	CreatedAt time.Time
	UpdatedAt time.Time
}
