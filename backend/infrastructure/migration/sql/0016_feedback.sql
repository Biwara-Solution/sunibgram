-- Feedback goes to the admins. It is no longer a public list that people vote on.
DROP TABLE feedback_votes;
-- The form asks what happened, and has no title.
UPDATE feedbacks SET body = title || E'\n\n' || body;
ALTER TABLE feedbacks DROP COLUMN title;
