package seeder

import (
	"log"

	"gorm.io/gorm"

	violationmodel "github.com/sunibgram/domain/model/violation"
)

var violationSeeds = []violationmodel.Violation{
	{Name: "Spam", Description: "The same thing again and again, or an ad"},
	{Name: "Harassment", Description: "Attacks or bullies someone"},
	{Name: "Hate Speech", Description: "Attacks people for who they are"},
	{Name: "Misinformation", Description: "Says something false as if it were true"},
	{Name: "Nudity/Sexual Content", Description: "Shows nudity or sex"},
	{Name: "Violence", Description: "Threatens or shows harm"},
	{Name: "Copyright Infringement", Description: "Uses work that belongs to someone else"},
	{Name: "Other", Description: "None of these"},
}

func SeedViolation(db *gorm.DB) {
	if !isEmpty(db, &violationmodel.Violation{}) {
		return
	}
	for _, seed := range violationSeeds {
		violation := seed
		if err := db.Where(violationmodel.Violation{Name: seed.Name}).FirstOrCreate(&violation).Error; err != nil {
			log.Printf("violation seeder: failed to seed violation %s: %v", seed.Name, err)
			continue
		}
	}
}
