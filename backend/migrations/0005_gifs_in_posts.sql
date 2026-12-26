-- A GIF in a post stays at KLIPY, whose terms do not allow a copy in our storage. Such a row has no object_name.
ALTER TABLE thread_media ADD COLUMN gif_url text NOT NULL DEFAULT '';
COMMENT ON TABLE thread_media IS 'Photos and videos of posts, and the addresses of their GIFs.';
