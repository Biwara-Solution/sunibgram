package adminroute

import (
	"github.com/gofiber/fiber/v2"

	authctrl "github.com/sunibgram/webapi/controller/auth"
	cachectrl "github.com/sunibgram/webapi/controller/cache"
	categoryctrl "github.com/sunibgram/webapi/controller/category"
	facultyctrl "github.com/sunibgram/webapi/controller/faculty"
	overviewctrl "github.com/sunibgram/webapi/controller/overview"
	rolectrl "github.com/sunibgram/webapi/controller/role"
	schemactrl "github.com/sunibgram/webapi/controller/schema"
	userctrl "github.com/sunibgram/webapi/controller/user"
	"github.com/sunibgram/webapi/middleware"
)

func RegisterAdminRoutes(api fiber.Router, authCtrl *authctrl.AuthController, roleCtrl *rolectrl.RoleController, userCtrl *userctrl.UserController, cacheCtrl *cachectrl.CacheController, schemaCtrl *schemactrl.SchemaController, overviewCtrl *overviewctrl.OverviewController, categoryCtrl *categoryctrl.CategoryController, facultyCtrl *facultyctrl.FacultyController) {
	admin := api.Group("/admin", middleware.Auth(), middleware.AdminOnly())

	admin.Get("/overview", overviewCtrl.Get)
	admin.Get("/categories", categoryCtrl.ListForAdmin)
	admin.Get("/faculties", facultyCtrl.ListForAdmin)

	roles := admin.Group("/roles")
	roles.Post("/", roleCtrl.Create)
	roles.Get("/", roleCtrl.GetAll)
	roles.Get("/:id", roleCtrl.GetByID)
	roles.Put("/:id", roleCtrl.Update)
	roles.Delete("/:id", roleCtrl.Delete)

	users := admin.Group("/users")
	users.Get("/", userCtrl.GetAll)
	users.Get("/:id", userCtrl.GetByID)
	users.Post("/:id/close", authCtrl.CloseAccount)
	users.Post("/:id/reopen", authCtrl.ReopenAccount)

	cache := admin.Group("/cache")
	cache.Post("/clear", cacheCtrl.Clear)

	schema := admin.Group("/schema")
	schema.Get("/", schemaCtrl.Get)
}
