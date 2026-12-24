-- "Arts" and "arts" are one name in the lists that an admin edits. A later double gets the first number
-- that is free.
DO $$
DECLARE t record; d record; fresh text; n int; taken bool;
BEGIN
    FOR t IN SELECT * FROM (VALUES
        ('roles', 'role_id', 'name', 'role_id', 90, ' '),
        ('faculties', 'faculty_id', 'faculty_name', 'faculty_id', 90, ' '),
        ('categories', 'id', 'name', 'created_at, id', 90, ' '),
        ('violations', 'id', 'name', 'created_at, id', 90, ' ')
    ) AS list(tbl, id, col, ord, longest, sep) LOOP
        FOR d IN EXECUTE format('SELECT id, name FROM (SELECT %1$I::text AS id, %2$I AS name,
                row_number() OVER (PARTITION BY lower(%2$I) ORDER BY %3$s) AS n FROM %4$I) x WHERE n > 1', t.id, t.col, t.ord, t.tbl) LOOP
            n := 1;
            LOOP
                n := n + 1;
                fresh := left(d.name, t.longest) || t.sep || n;
                EXECUTE format('SELECT EXISTS (SELECT 1 FROM %I WHERE lower(%I) = lower($1))', t.tbl, t.col) INTO taken USING fresh;
                EXIT WHEN NOT taken;
            END LOOP;
            EXECUTE format('UPDATE %I SET %I = $1 WHERE %I::text = $2', t.tbl, t.col, t.id) USING fresh, d.id;
        END LOOP;
    END LOOP;
END $$;

DROP INDEX idx_roles_name, idx_faculties_faculty_name, idx_categories_name, idx_violations_name;
CREATE UNIQUE INDEX idx_roles_name ON roles (lower(name));
CREATE UNIQUE INDEX idx_faculties_faculty_name ON faculties (lower(faculty_name));
CREATE UNIQUE INDEX idx_categories_name ON categories (lower(name));
CREATE UNIQUE INDEX idx_violations_name ON violations (lower(name));

-- An order that is not a list broke every page of that person.
UPDATE user_settings SET feed_order = '[]' WHERE jsonb_typeof(feed_order) <> 'array';
ALTER TABLE user_settings ADD CONSTRAINT chk_user_settings_feed_order CHECK (jsonb_typeof(feed_order) = 'array');
