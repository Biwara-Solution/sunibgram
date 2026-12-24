-- A post in a collection is always a saved post, so taking it out of Saved takes it out of every collection.
DELETE FROM bookmark_collection_items item
WHERE NOT EXISTS (SELECT 1 FROM bookmarks b WHERE b.user_id = item.user_id AND b.thread_id = item.thread_id);
ALTER TABLE bookmark_collection_items
    ADD CONSTRAINT fk_collection_items_bookmark FOREIGN KEY (user_id, thread_id)
    REFERENCES bookmarks(user_id, thread_id) ON DELETE CASCADE;

-- The number of posts is counted when it is shown. A stored number went wrong when a post was deleted.
ALTER TABLE bookmark_collections DROP COLUMN item_count;
