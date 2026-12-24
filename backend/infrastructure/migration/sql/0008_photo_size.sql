-- The app reserves the space of a photo before it loads. 0 means the size is not known.
ALTER TABLE thread_media
    ADD COLUMN width integer NOT NULL DEFAULT 0,
    ADD COLUMN height integer NOT NULL DEFAULT 0;
