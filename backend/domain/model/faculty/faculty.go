package facultymodel

type Faculty struct {
	FacultyID   uint   `gorm:"primaryKey;autoIncrement"`
	FacultyName string `gorm:"type:varchar(100);not null"`
}
