-- One pinned post per profile. The newest pin wins, and pinning another post replaces it.
DELETE FROM thread_pins a USING thread_pins b
WHERE a.user_id = b.user_id AND (a.created_at, a.thread_id) < (b.created_at, b.thread_id);
ALTER TABLE thread_pins DROP CONSTRAINT thread_pins_pkey, ADD PRIMARY KEY (user_id);
