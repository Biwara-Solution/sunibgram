package seeder

import "gorm.io/gorm"

// isEmpty keeps the lists that admins edit as they left them. Seeding them on every start brought
// back what an admin had renamed or deleted.
func isEmpty(db *gorm.DB, model any) bool {
	var count int64
	return db.Model(model).Count(&count).Error == nil && count == 0
}
