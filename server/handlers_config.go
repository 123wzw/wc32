package main

import (
	"net/http"

	"github.com/gin-gonic/gin"
)

func (a *App) ListConfigs(c *gin.Context) {
	username := c.GetString("username")

	gameIDs, err := a.storage.ListConfigs(username)
	if err != nil {
		c.JSON(http.StatusInternalServerError, ApiResponse{
			Success: false,
			Message: "Failed to list configs: " + err.Error(),
		})
		return
	}

	c.JSON(http.StatusOK, ApiResponse{
		Success: true,
		Data:    gameIDs,
	})
}

func (a *App) GetConfig(c *gin.Context) {
	username := c.GetString("username")
	gameID := c.Param("gameId")

	data, err := a.storage.GetConfig(username, gameID)
	if err != nil {
		c.JSON(http.StatusNotFound, ApiResponse{
			Success: false,
			Message: "Config not found",
		})
		return
	}

	c.JSON(http.StatusOK, ApiResponse{
		Success: true,
		Data:    string(data),
	})
}

func (a *App) UploadConfig(c *gin.Context) {
	username := c.GetString("username")
	gameID := c.Param("gameId")

	data := c.PostForm("data")
	if data == "" {
		c.JSON(http.StatusBadRequest, ApiResponse{
			Success: false,
			Message: "Missing data field",
		})
		return
	}

	if err := a.storage.SaveConfig(username, gameID, []byte(data)); err != nil {
		c.JSON(http.StatusInternalServerError, ApiResponse{
			Success: false,
			Message: "Failed to save config: " + err.Error(),
		})
		return
	}

	c.JSON(http.StatusOK, ApiResponse{
		Success: true,
		Message: "Config uploaded successfully",
	})
}

func (a *App) DeleteConfig(c *gin.Context) {
	username := c.GetString("username")
	gameID := c.Param("gameId")

	if err := a.storage.DeleteConfig(username, gameID); err != nil {
		c.JSON(http.StatusInternalServerError, ApiResponse{
			Success: false,
			Message: "Failed to delete config: " + err.Error(),
		})
		return
	}

	c.JSON(http.StatusOK, ApiResponse{
		Success: true,
		Message: "Config deleted successfully",
	})
}
