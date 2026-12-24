package facultyrepo

import (
	"context"
	"errors"
	"fmt"

	"gorm.io/gorm"

	facultymodel "github.com/sunibgram/domain/model/faculty"
	facultyrepoiface "github.com/sunibgram/domain/repository/faculty"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

type facultyRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
	cache   *cache.Cache
}

type cachedFaculties struct {
	Faculties []facultymodel.Faculty
	Total     int64
}

func NewFacultyRepository(writeDB, readDB *gorm.DB, c ...*cache.Cache) facultyrepoiface.IFacultyRepository {
	var redisCache *cache.Cache
	if len(c) > 0 {
		redisCache = c[0]
	}
	return &facultyRepository{writeDB: writeDB, readDB: readDB, cache: redisCache}
}

func facultyIDKey(id uint) string {
	return fmt.Sprintf("faculty:id:%d", id)
}

func facultyListKey(page, limit int) string {
	return fmt.Sprintf("faculty:list:page:%d:limit:%d", page, limit)
}

func (r *facultyRepository) Save(faculty *facultymodel.Faculty) error {
	if err := r.writeDB.Create(faculty).Error; err != nil {
		return infrarepoShared.NameError(err)
	}
	r.invalidateFacultyList()
	return nil
}

func (r *facultyRepository) FindAll(page, limit int) ([]facultymodel.Faculty, int64, error) {
	ctx := context.Background()
	key := facultyListKey(page, limit)
	var cached cachedFaculties
	if r.cache != nil {
		if err := r.cache.Get(ctx, key, &cached); err == nil {
			return cached.Faculties, cached.Total, nil
		}
	}

	var faculties []facultymodel.Faculty
	var total int64
	if err := r.readDB.Model(&facultymodel.Faculty{}).Count(&total).Error; err != nil {
		return nil, 0, err
	}
	offset := (page - 1) * limit
	if err := r.readDB.Order("faculty_name").Offset(offset).Limit(limit).Find(&faculties).Error; err != nil {
		return nil, 0, err
	}
	if r.cache != nil {
		// FacultyTTL == 24h equals TagTTL exactly. Tag set must outlive any
		// cached value registered under it, so refresh tag TTL on Set instead
		// of relying on stale members.
		if err := r.cache.Fill(ctx, key, cachedFaculties{Faculties: faculties, Total: total}, cache.FacultyTTL); err == nil {
			r.cache.RegisterCacheKey(ctx, infrarepoShared.FacultyListTag(), key)
		}
	}
	return faculties, total, nil
}

func (r *facultyRepository) FindByID(id uint) (*facultymodel.Faculty, error) {
	ctx := context.Background()
	key := facultyIDKey(id)
	var faculty facultymodel.Faculty
	if r.cache != nil {
		if err := r.cache.Get(ctx, key, &faculty); err == nil {
			return &faculty, nil
		}
	}
	if err := r.readDB.First(&faculty, "faculty_id = ?", id).Error; err != nil {
		return nil, err
	}
	if r.cache != nil {
		_ = r.cache.Fill(ctx, key, faculty, cache.FacultyTTL)
	}
	return &faculty, nil
}

func (r *facultyRepository) Update(faculty *facultymodel.Faculty) error {
	result := r.writeDB.Model(faculty).Where("faculty_id = ?", faculty.FacultyID).
		UpdateColumn("faculty_name", faculty.FacultyName)
	if result.Error != nil {
		return infrarepoShared.NameError(result.Error)
	}
	if result.RowsAffected == 0 {
		return errors.New("faculty not found")
	}
	r.invalidateFacultyUpdate(faculty.FacultyID)
	return nil
}

func (r *facultyRepository) Delete(id uint) error {
	result := r.writeDB.Delete(&facultymodel.Faculty{}, "faculty_id = ?", id)
	if result.Error != nil {
		return infrarepoShared.NameError(result.Error)
	}
	if result.RowsAffected == 0 {
		return errors.New("faculty not found")
	}
	r.invalidateFacultyUpdate(id)
	return nil
}

func (r *facultyRepository) CountStudents() (map[uint]int, error) {
	var rows []struct {
		FacultyID uint
		Count     int
	}
	if err := r.readDB.Table("user_faculties").Select("faculty_id, count(*) AS count").Group("faculty_id").Scan(&rows).Error; err != nil {
		return nil, err
	}
	counts := make(map[uint]int, len(rows))
	for _, row := range rows {
		counts[row.FacultyID] = row.Count
	}
	return counts, nil
}

func (r *facultyRepository) invalidateFacultyList() {
	if r.cache == nil {
		return
	}
	ctx := context.Background()
	_ = r.cache.InvalidateTag(ctx, infrarepoShared.FacultyListTag())
	infrarepoShared.InvalidateExploreCache(ctx, r.cache)
}

func (r *facultyRepository) invalidateFacultyUpdate(id uint) {
	if r.cache == nil {
		return
	}
	ctx := context.Background()
	_ = r.cache.Forget(ctx, facultyIDKey(id))
	_ = r.cache.InvalidateTag(ctx, infrarepoShared.FacultyListTag())
	// profile:user:*, userfaculty:user:*, user:meta:*
	// still SCAN — admin op, no global tag for those families.
	_ = r.cache.DeleteByPatterns(ctx,
		"profile:user:*",
		"userfaculty:user:*",
		"user:meta:*",
	)
	infrarepoShared.InvalidateExploreCache(ctx, r.cache)
}
