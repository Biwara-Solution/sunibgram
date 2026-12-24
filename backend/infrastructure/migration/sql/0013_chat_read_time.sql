-- When a member last read something, for "Read 14:30" under a message.
ALTER TABLE chat_room_members ADD COLUMN last_read_at timestamptz;
