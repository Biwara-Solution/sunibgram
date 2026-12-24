package userprofileroute

import (
	"github.com/gofiber/fiber/v2"

	userprofilectrl "github.com/sunibgram/webapi/controller/user_profile"
)

func RegisterProfileRoutes(api fiber.Router, ctrl *userprofilectrl.UserProfileController, auth fiber.Handler) {
	profile := api.Group("/profile")
	profile.Get("/me", auth, ctrl.GetMyProfile)
	profile.Put("/me", auth, ctrl.UpdateProfile)
	profile.Get("/me/onboarding/status", auth, ctrl.GetOnboardingStatus)
	profile.Post("/me/onboarding/complete", auth, ctrl.CompleteOnboarding)
	profile.Get("/:id", auth, ctrl.GetProfile)
	profile.Get("/:id/username-history", auth, ctrl.GetUsernameHistory)
}
