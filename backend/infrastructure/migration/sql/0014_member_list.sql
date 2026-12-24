-- The member list shows admins first, then everyone in the order they joined.
CREATE INDEX idx_community_members_list ON community_members (community_id, role, joined_at, user_id);
DROP INDEX idx_community_members_joined;

-- Since when someone is an admin. An admin manages only those who became one later.
ALTER TABLE community_members ADD COLUMN admin_since timestamptz;
UPDATE community_members SET admin_since = joined_at WHERE role = 'ADMIN';
