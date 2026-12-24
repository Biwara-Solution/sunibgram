package communitymembermodel

import (
	"testing"
	"time"
)

func TestCanManage(t *testing.T) {
	early, late := time.Now().Add(-time.Hour), time.Now()
	admin := CommunityMember{UserID: 1, Role: CommunityMemberRoleAdmin, AdminSince: &early}
	newAdmin := CommunityMember{UserID: 2, Role: CommunityMemberRoleAdmin, AdminSince: &late}
	member := CommunityMember{UserID: 3, Role: CommunityMemberRoleMember}
	for _, c := range []struct {
		name          string
		actor, target CommunityMember
		want          bool
	}{
		{"admin and member", admin, member, true},
		{"new admin and member", newAdmin, member, true},
		{"admin and someone who became an admin later", admin, newAdmin, true},
		{"new admin and the first admin", newAdmin, admin, false},
		{"admin and themselves", admin, admin, false},
		{"member and member", member, CommunityMember{UserID: 4, Role: CommunityMemberRoleMember}, false},
		{"someone who is not in the community", CommunityMember{UserID: 5}, member, false},
	} {
		if got := c.actor.CanManage(c.target.UserID, c.target.Role, c.target.AdminSince); got != c.want {
			t.Errorf("%s: got %v", c.name, got)
		}
	}
}
