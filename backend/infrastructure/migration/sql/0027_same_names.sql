-- "Arts" and "arts" are one name in the lists that an admin edits. A later double gets a number.
WITH doubles AS (SELECT role_id AS id, row_number() OVER (PARTITION BY lower(name) ORDER BY role_id) AS n FROM roles)
UPDATE roles SET name = left(name, 90) || ' ' || n FROM doubles WHERE role_id = id AND n > 1;
WITH doubles AS (SELECT faculty_id AS id, row_number() OVER (PARTITION BY lower(faculty_name) ORDER BY faculty_id) AS n FROM faculties)
UPDATE faculties SET faculty_name = left(faculty_name, 90) || ' ' || n FROM doubles WHERE faculty_id = id AND n > 1;
WITH doubles AS (SELECT id AS old, row_number() OVER (PARTITION BY lower(name) ORDER BY created_at, id) AS n FROM categories)
UPDATE categories SET name = left(name, 90) || ' ' || n FROM doubles WHERE id = old AND n > 1;
WITH doubles AS (SELECT id AS old, row_number() OVER (PARTITION BY lower(name) ORDER BY created_at, id) AS n FROM violations)
UPDATE violations SET name = left(name, 90) || ' ' || n FROM doubles WHERE id = old AND n > 1;

DROP INDEX idx_roles_name, idx_faculties_faculty_name, idx_categories_name, idx_violations_name;
CREATE UNIQUE INDEX idx_roles_name ON roles (lower(name));
CREATE UNIQUE INDEX idx_faculties_faculty_name ON faculties (lower(faculty_name));
CREATE UNIQUE INDEX idx_categories_name ON categories (lower(name));
CREATE UNIQUE INDEX idx_violations_name ON violations (lower(name));

-- An order that is not a list broke every page of that person.
UPDATE user_settings SET feed_order = '[]' WHERE jsonb_typeof(feed_order) <> 'array';
ALTER TABLE user_settings ADD CONSTRAINT chk_user_settings_feed_order CHECK (jsonb_typeof(feed_order) = 'array');
