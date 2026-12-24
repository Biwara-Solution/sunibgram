package infrarepoShared

// FacultyNameColumn gives the faculty of the person in the table or alias users.
const FacultyNameColumn = `COALESCE((SELECT f.faculty_name FROM user_faculties uf
	JOIN faculties f ON f.faculty_id = uf.faculty_id
	WHERE uf.user_id = users.user_id ORDER BY f.faculty_id LIMIT 1), '') AS faculty_name`
