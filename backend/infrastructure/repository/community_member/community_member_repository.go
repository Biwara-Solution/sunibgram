package communitymemberrepo

import (
	"context"
	"errors"
	"time"

	"gorm.io/gorm"
	"gorm.io/gorm/clause"

	communitymodel "github.com/sunibgram/domain/model/community"
	communitymembermodel "github.com/sunibgram/domain/model/community_member"
	communitymemberrepoiface "github.com/sunibgram/domain/repository/community_member"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
	communityrepo "github.com/sunibgram/infrastructure/repository/community"
)

type communityMemberRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
	cache   *cache.Cache
}

func NewCommunityMemberRepository(writeDB, readDB *gorm.DB, c *cache.Cache) communitymemberrepoiface.ICommunityMemberRepository {
	return &communityMemberRepository{writeDB: writeDB, readDB: readDB, cache: c}
}

func (r *communityMemberRepository) Save(member *communitymembermodel.CommunityMember) error {
	member.JoinedAt = time.Now()
	if err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		// This locks the community, as Ban does. So nobody slips in while they are being banned.
		if err := addToMemberCount(tx, member.CommunityID, 1); err != nil {
			return err
		}
		if banned, err := isBanned(tx, member.CommunityID, member.UserID); err != nil {
			return err
		} else if banned {
			return errors.New(communitymembermodel.BannedMessage)
		}
		result := tx.Clauses(clause.OnConflict{DoNothing: true}).Create(member)
		if result.Error != nil {
			return result.Error
		}
		if result.RowsAffected == 0 {
			return errors.New("already a member")
		}
		return tx.Exec("DELETE FROM community_requests WHERE community_id = ? AND user_id = ?", member.CommunityID, member.UserID).Error
	}); err != nil {
		return err
	}
	r.forget(member.CommunityID, member.UserID)
	return nil
}

func (r *communityMemberRepository) FindMember(communityID, userID uint) (*communitymembermodel.CommunityMember, error) {
	var member communitymembermodel.CommunityMember
	if err := r.readDB.Where("community_id = ? AND user_id = ?", communityID, userID).First(&member).Error; err != nil {
		return nil, err
	}
	return &member, nil
}

func (r *communityMemberRepository) FindPeople(ctx context.Context, communityID, viewerID uint, role communitymembermodel.CommunityMemberRole, query string, withBlocked bool, page, limit int) ([]communitymembermodel.Person, error) {
	where := "m.community_id = @community AND users.delete_after IS NULL"
	if role != "" {
		where += " AND m.role = @role"
	}
	if query != "" {
		where += " AND (users.user_name ILIKE @query OR users.name ILIKE @query)"
	}
	if !withBlocked {
		where += ` AND NOT EXISTS (SELECT 1 FROM user_blocks b
			WHERE (b.blocker_id = @viewer AND b.blocked_id = m.user_id) OR (b.blocker_id = m.user_id AND b.blocked_id = @viewer))`
	}
	people := []communitymembermodel.Person{}
	// ADMIN comes before MEMBER in the alphabet.
	err := r.readDB.WithContext(ctx).Raw(`WITH page AS (
			SELECT m.user_id, m.role, m.joined_at, m.admin_since, users.user_name AS username, users.name
			FROM community_members m JOIN users ON users.user_id = m.user_id
			WHERE `+where+`
			ORDER BY m.role, m.joined_at, m.user_id LIMIT @limit OFFSET @offset
		)
		SELECT users.*, COALESCE(p.avatar_object_name, '') AS avatar_object_name, `+infrarepoShared.FacultyNameColumn+`,
			EXISTS (SELECT 1 FROM user_relationships f WHERE f.follower_id = @viewer AND f.following_id = users.user_id) AS is_following
		FROM page AS users LEFT JOIN user_profiles p ON p.user_id = users.user_id
		ORDER BY users.role, users.joined_at, users.user_id`,
		map[string]any{
			"community": communityID, "viewer": viewerID, "role": role, "query": infrarepoShared.LikePattern(query),
			"limit": limit, "offset": (page - 1) * limit,
		}).Scan(&people).Error
	return people, err
}

func (r *communityMemberRepository) AdminIDs(communityID uint) ([]uint, error) {
	var ids []uint
	err := r.readDB.Model(&communitymembermodel.CommunityMember{}).
		Where("community_id = ? AND role = ?", communityID, communitymembermodel.CommunityMemberRoleAdmin).
		Pluck("user_id", &ids).Error
	return ids, err
}

func (r *communityMemberRepository) Delete(communityID, userID uint) error {
	if err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		if err := keepAnAdmin(tx, communityID, userID); err != nil {
			return err
		}
		removed, err := removeMember(tx, communityID, userID)
		if err == nil && !removed {
			return errors.New("member not found")
		}
		return err
	}); err != nil {
		return err
	}
	r.forget(communityID, userID)
	return nil
}

func removeMember(tx *gorm.DB, communityID, userID uint) (removed bool, err error) {
	result := tx.Delete(&communitymembermodel.CommunityMember{}, "community_id = ? AND user_id = ?", communityID, userID)
	if result.Error != nil || result.RowsAffected == 0 {
		return false, result.Error
	}
	if err := tx.Exec("DELETE FROM user_community_pins WHERE community_id = ? AND user_id = ?", communityID, userID).Error; err != nil {
		return false, err
	}
	return true, addToMemberCount(tx, communityID, -1)
}

func (r *communityMemberRepository) Ban(communityID, userID, adminID uint, reason string) error {
	if err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		if err := lockCommunity(tx, communityID); err != nil {
			return err
		}
		var admins int64
		if err := tx.Model(&communitymembermodel.CommunityMember{}).
			Where("community_id = ? AND user_id = ? AND role = ?", communityID, userID, communitymembermodel.CommunityMemberRoleAdmin).
			Count(&admins).Error; err != nil {
			return err
		}
		if admins > 0 {
			return errors.New("take the admin role first")
		}
		if _, err := removeMember(tx, communityID, userID); err != nil {
			return err
		}
		for _, query := range []string{
			"DELETE FROM community_requests WHERE community_id = ? AND user_id = ?",
			`DELETE FROM community_event_invitees i USING community_events e
				WHERE e.id = i.community_event_id AND e.community_id = ? AND i.user_id = ?`,
		} {
			if err := tx.Exec(query, communityID, userID).Error; err != nil {
				return err
			}
		}
		// When two admins ban at the same moment, the first ban stays.
		return tx.Exec(`INSERT INTO community_bans (community_id, user_id, banned_by, reason) VALUES (?, ?, ?, ?)
			ON CONFLICT DO NOTHING`, communityID, userID, adminID, reason).Error
	}); err != nil {
		return err
	}
	r.forget(communityID, userID)
	return nil
}

func (r *communityMemberRepository) LiftBan(communityID, userID uint) error {
	result := r.writeDB.Exec("DELETE FROM community_bans WHERE community_id = ? AND user_id = ?", communityID, userID)
	if result.Error != nil {
		return result.Error
	}
	if result.RowsAffected == 0 {
		return errors.New("ban not found")
	}
	r.forget(communityID, userID)
	return nil
}

func (r *communityMemberRepository) IsBanned(communityID, userID uint) (bool, error) {
	return isBanned(r.readDB, communityID, userID)
}

func isBanned(db *gorm.DB, communityID, userID uint) (bool, error) {
	var banned bool
	err := db.Raw("SELECT EXISTS (SELECT 1 FROM community_bans WHERE community_id = ? AND user_id = ?)", communityID, userID).Scan(&banned).Error
	return banned, err
}

func (r *communityMemberRepository) FindBanned(ctx context.Context, communityID uint, page, limit int) ([]communitymembermodel.BannedPerson, error) {
	people := []communitymembermodel.BannedPerson{}
	err := r.readDB.WithContext(ctx).Raw(`SELECT users.user_id, users.user_name AS username, b.reason, b.created_at,
			COALESCE(p.avatar_object_name, '') AS avatar_object_name, `+infrarepoShared.FacultyNameColumn+`,
			COALESCE(b.banned_by, 0) AS banned_by, COALESCE(CASE WHEN admin.delete_after IS NULL THEN admin.user_name END, '') AS banned_name
		FROM community_bans b JOIN users ON users.user_id = b.user_id
		LEFT JOIN users admin ON admin.user_id = b.banned_by
		LEFT JOIN user_profiles p ON p.user_id = b.user_id
		WHERE b.community_id = ? AND users.delete_after IS NULL
		ORDER BY b.created_at DESC, b.user_id LIMIT ? OFFSET ?`, communityID, limit, (page-1)*limit).Scan(&people).Error
	return people, err
}

func (r *communityMemberRepository) UpdateRole(communityID, userID uint, role communitymembermodel.CommunityMemberRole) error {
	return r.writeDB.Transaction(func(tx *gorm.DB) error {
		since := gorm.Expr("COALESCE(admin_since, now())")
		if role != communitymembermodel.CommunityMemberRoleAdmin {
			since = gorm.Expr("NULL")
			if err := keepAnAdmin(tx, communityID, userID); err != nil {
				return err
			}
		}
		result := tx.Model(&communitymembermodel.CommunityMember{}).
			Where("community_id = ? AND user_id = ?", communityID, userID).
			UpdateColumns(map[string]any{"role": role, "admin_since": since})
		if result.Error == nil && result.RowsAffected == 0 {
			return errors.New("member not found")
		}
		return result.Error
	})
}

// keepAnAdmin stops the only admin from going. Someone who is deleting their account does not count.
// It locks the community, so two admins who go at the same moment are checked one after the other.
func keepAnAdmin(tx *gorm.DB, communityID, userID uint) error {
	if err := lockCommunity(tx, communityID); err != nil {
		return err
	}
	var admins []uint
	if err := tx.Model(&communitymembermodel.CommunityMember{}).
		Where("community_id = ? AND role = ?", communityID, communitymembermodel.CommunityMemberRoleAdmin).
		Where(infrarepoShared.NotLeaving("community_members.user_id")).Limit(2).Pluck("user_id", &admins).Error; err != nil {
		return err
	}
	if len(admins) == 1 && admins[0] == userID {
		return errors.New("you are the only admin")
	}
	return nil
}

func lockCommunity(tx *gorm.DB, communityID uint) error {
	return tx.Exec("SELECT 1 FROM communities WHERE community_id = ? FOR UPDATE", communityID).Error
}

func addToMemberCount(tx *gorm.DB, communityID uint, delta int) error {
	return tx.Model(&communitymodel.Community{}).Where("community_id = ?", communityID).
		UpdateColumn("member_count", gorm.Expr("GREATEST(member_count + ?, 0)", delta)).Error
}

// forget drops the community, for its number of members, and the lists of this person. Everyone else
// sees the new number in their lists within a minute.
func (r *communityMemberRepository) forget(communityID, userID uint) {
	if r.cache == nil {
		return
	}
	ctx := context.Background()
	_ = r.cache.Forget(ctx, communityrepo.CommunityIDKey(communityID))
	infrarepoShared.ForgetExploreOf(ctx, r.cache, userID)
}

func (r *communityMemberRepository) Among(communityID uint, people []uint) (members, banned []uint, err error) {
	if len(people) == 0 {
		return nil, nil, nil
	}
	const where = "community_id = ? AND user_id IN ?"
	if err := r.readDB.Table("community_members").Where(where, communityID, people).Pluck("user_id", &members).Error; err != nil {
		return nil, nil, err
	}
	err = r.readDB.Table("community_bans").Where(where, communityID, people).Pluck("user_id", &banned).Error
	return members, banned, err
}
