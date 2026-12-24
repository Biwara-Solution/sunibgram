package adminroute

import (
	"github.com/gofiber/fiber/v2"

	cachectrl "github.com/sunibgram/webapi/controller/cache"
	categoryctrl "github.com/sunibgram/webapi/controller/category"
	overviewctrl "github.com/sunibgram/webapi/controller/overview"
	rolectrl "github.com/sunibgram/webapi/controller/role"
	schemactrl "github.com/sunibgram/webapi/controller/schema"
	userctrl "github.com/sunibgram/webapi/controller/user"
	"github.com/sunibgram/webapi/middleware"
)

func RegisterAdminRoutes(api fiber.Router, roleCtrl *rolectrl.RoleController, userCtrl *userctrl.UserController, cacheCtrl *cachectrl.CacheController, schemaCtrl *schemactrl.SchemaController, overviewCtrl *overviewctrl.OverviewController, categoryCtrl *categoryctrl.CategoryController) {
	admin := api.Group("/admin", middleware.Auth(), middleware.AdminOnly())

	admin.Get("/overview", overviewCtrl.Get)
	admin.Get("/categories", categoryCtrl.ListForAdmin)

	roles := admin.Group("/roles")
	roles.Post("/", roleCtrl.Create)
	roles.Get("/", roleCtrl.GetAll)
	roles.Get("/:id", roleCtrl.GetByID)
	roles.Put("/:id", roleCtrl.Update)
	roles.Delete("/:id", roleCtrl.Delete)

	users := admin.Group("/users")
	users.Get("/", userCtrl.GetAll)
	users.Get("/:id", userCtrl.GetByID)

	cache := admin.Group("/cache")
	cache.Post("/clear", cacheCtrl.Clear)

	schema := admin.Group("/schema")
	schema.Get("/", schemaCtrl.Get)
}
