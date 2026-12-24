package categoryuc

import (
	"errors"
	"strings"

	"github.com/google/uuid"

	categorymodel "github.com/sunibgram/domain/model/category"
	categoryrepoiface "github.com/sunibgram/domain/repository/category"
	categorysvciface "github.com/sunibgram/domain/service/category"
)

type CategoryService struct {
	categoryRepo categoryrepoiface.ICategoryRepository
}

func NewCategoryService(categoryRepo categoryrepoiface.ICategoryRepository) categorysvciface.ICategoryService {
	return &CategoryService{categoryRepo: categoryRepo}
}

func (s *CategoryService) Create(name string) error {
	name = strings.TrimSpace(name)
	if err := categorymodel.ValidateName(name); err != nil {
		return err
	}
	return s.categoryRepo.Save(&categorymodel.Category{Name: name})
}

func (s *CategoryService) GetAll() ([]categorymodel.Category, error) {
	return s.categoryRepo.FindAll()
}

func (s *CategoryService) Update(id uuid.UUID, name string) error {
	name = strings.TrimSpace(name)
	if err := categorymodel.ValidateName(name); err != nil {
		return err
	}

	category, err := s.categoryRepo.FindByID(id)
	if err != nil {
		return errors.New("category not found")
	}
	category.Name = name
	return s.categoryRepo.Update(category)
}

func (s *CategoryService) Delete(id uuid.UUID) error {
	if _, err := s.categoryRepo.FindByID(id); err != nil {
		return errors.New("category not found")
	}
	return s.categoryRepo.Delete(id)
}

func (s *CategoryService) CountCommunities() (map[uuid.UUID]int, error) {
	return s.categoryRepo.CountCommunities()
}
