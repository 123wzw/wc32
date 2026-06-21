package main

import (
	"log"
	"os"

	"github.com/gin-gonic/gin"
)

type App struct {
	router    *gin.Engine
	auth      *AuthService
	storage   *StorageService
	jwtSecret string
	uploadDir string
}

func NewApp() *App {
	jwtSecret := getEnv("JWT_SECRET", "game-config-sync-secret-key")
	uploadDir := getEnv("UPLOAD_DIR", "./data")

	if err := os.MkdirAll(uploadDir, 0755); err != nil {
		log.Fatalf("Failed to create upload directory: %v", err)
	}

	app := &App{
		router:    gin.Default(),
		auth:      NewAuthService(jwtSecret),
		storage:   NewStorageService(uploadDir),
		jwtSecret: jwtSecret,
		uploadDir: uploadDir,
	}

	app.setupRoutes()
	return app
}

func (a *App) setupRoutes() {
	api := a.router.Group("/api")
	{
		auth := api.Group("/auth")
		{
			auth.POST("/register", a.Register)
			auth.POST("/login", a.Login)
		}

		configs := api.Group("/configs")
		configs.Use(a.AuthMiddleware())
		{
			configs.GET("", a.ListConfigs)
			configs.GET("/:gameId", a.GetConfig)
			configs.PUT("/:gameId", a.UploadConfig)
			configs.DELETE("/:gameId", a.DeleteConfig)
		}
	}
}

func (a *App) Run(addr string) error {
	log.Printf("Server starting on %s", addr)
	log.Printf("Upload directory: %s", a.uploadDir)
	return a.router.Run(addr)
}

func getEnv(key, defaultValue string) string {
	if value := os.Getenv(key); value != "" {
		return value
	}
	return defaultValue
}

func main() {
	app := NewApp()
	addr := getEnv("SERVER_ADDR", ":8080")
	if err := app.Run(addr); err != nil {
		log.Fatalf("Failed to start server: %v", err)
	}
}
