-- Covers unsent messages too, so deleting a room and finding its newest message do not read the whole table.
DROP INDEX idx_chats_room_recent;
CREATE INDEX idx_chats_room_recent ON chats (room_id, chat_id DESC);

-- One number per member replaces one row per message and reader.
ALTER TABLE chat_room_members ADD COLUMN last_read_chat_id bigint NOT NULL DEFAULT 0;
UPDATE chat_room_members m SET last_read_chat_id =
    COALESCE((SELECT max(c.chat_id) FROM chats c WHERE c.room_id = m.room_id), 0);
DROP TABLE chat_reads;
ALTER TABLE chats DROP COLUMN is_read;

-- Two people share at most one private room.
ALTER TABLE chat_rooms ADD COLUMN pair_key varchar(41);
UPDATE chat_rooms r SET pair_key = first.pair_key
FROM (
    SELECT DISTINCT ON (pair_key) room_id, pair_key
    FROM (
        SELECT m.room_id, min(m.user_id) || ':' || max(m.user_id) AS pair_key
        FROM chat_room_members m JOIN chat_rooms USING (room_id)
        WHERE type = 'private'
        GROUP BY m.room_id HAVING count(*) = 2
    ) pairs
    ORDER BY pair_key, room_id
) first
WHERE first.room_id = r.room_id;
CREATE UNIQUE INDEX idx_chat_rooms_pair ON chat_rooms (pair_key);
