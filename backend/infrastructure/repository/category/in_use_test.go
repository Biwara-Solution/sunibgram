package categoryrepo_test

import (
	"testing"

	categorymodel "github.com/sunibgram/domain/model/category"
	categoryrepo "github.com/sunibgram/infrastructure/repository/category"
	facultyrepo "github.com/sunibgram/infrastructure/repository/faculty"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestListsThatAreInUse(t *testing.T) {
	db, c := testdb.Open(t)
	categories, faculties := categoryrepo.NewCategoryRepository(db, db, c), facultyrepo.NewFacultyRepository(db, db, c)
	for _, s := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (1, 'u', 'u', 'u@test', '', (SELECT min(role_id) FROM roles))",
		"INSERT INTO communities (user_id, name, category_id) VALUES (1, 'UX', (SELECT id FROM categories WHERE name = 'Arts'))",
		"INSERT INTO user_faculties (user_id, faculty_id) VALUES (1, 1)",
	} {
		if err := db.Exec(s).Error; err != nil {
			t.Fatal(err)
		}
	}
	var arts, career categorymodel.Category
	db.First(&arts, "name = 'Arts'")
	db.First(&career, "name = 'Career'")
	says := func(what string, err error, want string) {
		t.Helper()
		if (err == nil && want != "") || (err != nil && err.Error() != want) {
			t.Errorf("%s: got %v, want %q", what, err, want)
		}
	}
	says("a category with a community", categories.Delete(arts.ID), "still in use")
	says("a category without", categories.Delete(career.ID), "")
	says("a name twice", categories.Save(&categorymodel.Category{Name: "Arts"}), "name is already used")
	says("a faculty with a student", faculties.Delete(1), "still in use")
	says("a faculty without", faculties.Delete(2), "")
	if counts, err := categories.CountCommunities(); err != nil || len(counts) != 1 || counts[arts.ID] != 1 {
		t.Errorf("wrong counts: %v (%v)", counts, err)
	}
}
