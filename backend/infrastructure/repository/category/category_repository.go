package categoryrepo

import (
	"context"
	"errors"
	"fmt"
	"time"

	"github.com/google/uuid"
	"gorm.io/gorm"

	categorymodel "github.com/sunibgram/domain/model/category"
	categoryrepoiface "github.com/sunibgram/domain/repository/category"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

const categoryTTL = 24 * time.Hour

type categoryRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
	cache   *cache.Cache
}

func NewCategoryRepository(writeDB, readDB *gorm.DB, c *cache.Cache) categoryrepoiface.ICategoryRepository {
	return &categoryRepository{writeDB: writeDB, readDB: readDB, cache: c}
}

func categoryAllKey() string {
	return "category:all"
}

func categoryIDKey(id uuid.UUID) string {
	return fmt.Sprintf("category:id:%s", id.String())
}

func (r *categoryRepository) Save(category *categorymodel.Category) error {
	if err := r.writeDB.Create(category).Error; err != nil {
		return infrarepoShared.NameError(err)
	}
	r.invalidateCategoryList()
	return nil
}

func (r *categoryRepository) FindAll() ([]categorymodel.Category, error) {
	ctx := context.Background()
	var categories []categorymodel.Category
	if r.cache != nil {
		if err := r.cache.Get(ctx, categoryAllKey(), &categories); err == nil {
			return categories, nil
		}
	}

	if err := r.readDB.Order("name ASC").Find(&categories).Error; err != nil {
		return nil, err
	}
	if r.cache != nil {
		_ = r.cache.Fill(ctx, categoryAllKey(), categories, categoryTTL)
		entries := make(map[string]any, len(categories))
		for _, category := range categories {
			entries[categoryIDKey(category.ID)] = category
		}
		_ = r.cache.FillMany(ctx, entries, categoryTTL)
	}
	return categories, nil
}

func (r *categoryRepository) FindByID(id uuid.UUID) (*categorymodel.Category, error) {
	ctx := context.Background()
	var category categorymodel.Category
	if r.cache != nil {
		if err := r.cache.Get(ctx, categoryIDKey(id), &category); err == nil {
			return &category, nil
		}
	}

	categories, err := r.FindAll()
	if err != nil {
		return nil, err
	}
	for i := range categories {
		if categories[i].ID == id {
			return &categories[i], nil
		}
	}
	return nil, gorm.ErrRecordNotFound
}

func (r *categoryRepository) Update(category *categorymodel.Category) error {
	result := r.writeDB.Model(&categorymodel.Category{}).
		Where("id = ?", category.ID).
		Updates(map[string]any{
			"name": category.Name,
		})
	if result.Error != nil {
		return infrarepoShared.NameError(result.Error)
	}
	if result.RowsAffected == 0 {
		return errors.New("category not found")
	}
	r.invalidateCategoryUpdate(category.ID)
	return nil
}

func (r *categoryRepository) CountCommunities() (map[uuid.UUID]int, error) {
	var rows []struct {
		CategoryID uuid.UUID
		Count      int
	}
	if err := r.readDB.Table("communities").Select("category_id, count(*) AS count").
		Where("category_id IS NOT NULL").Group("category_id").Scan(&rows).Error; err != nil {
		return nil, err
	}
	counts := make(map[uuid.UUID]int, len(rows))
	for _, row := range rows {
		counts[row.CategoryID] = row.Count
	}
	return counts, nil
}

func (r *categoryRepository) Delete(id uuid.UUID) error {
	result := r.writeDB.Delete(&categorymodel.Category{}, "id = ?", id)
	if result.Error != nil {
		return infrarepoShared.NameError(result.Error)
	}
	if result.RowsAffected == 0 {
		return errors.New("category not found")
	}
	r.invalidateCategoryUpdate(id)
	return nil
}

func (r *categoryRepository) invalidateCategoryList() {
	if r.cache == nil {
		return
	}
	_ = r.cache.Forget(context.Background(), categoryAllKey())
}

func (r *categoryRepository) invalidateCategoryUpdate(id uuid.UUID) {
	if r.cache == nil {
		return
	}
	ctx := context.Background()
	_ = r.cache.Forget(ctx, categoryAllKey(), categoryIDKey(id))
	_ = r.cache.InvalidateTag(ctx, infrarepoShared.CommunityIDGlobalTag())
	infrarepoShared.InvalidateExploreCache(ctx, r.cache)
}
