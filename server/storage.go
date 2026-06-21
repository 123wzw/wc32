package main

import (
	"os"
	"path/filepath"
	"strings"
	"sync"
)

type ConfigInfo struct {
	GameID    string `json:"game_id"`
	Size      int64  `json:"size"`
	UpdatedAt string `json:"updated_at"`
}

type StorageService struct {
	baseDir string
	mu      sync.RWMutex
}

func NewStorageService(baseDir string) *StorageService {
	return &StorageService{
		baseDir: baseDir,
	}
}

func (s *StorageService) userDir(username string) string {
	return filepath.Join(s.baseDir, sanitizeFilename(username))
}

func (s *StorageService) configPath(username, gameID string) string {
	return filepath.Join(s.userDir(username), sanitizeFilename(gameID)+".enc")
}

func (s *StorageService) SaveConfig(username, gameID string, data []byte) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	userDir := s.userDir(username)
	if err := os.MkdirAll(userDir, 0755); err != nil {
		return err
	}

	path := s.configPath(username, gameID)
	return os.WriteFile(path, data, 0644)
}

func (s *StorageService) GetConfig(username, gameID string) ([]byte, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()

	path := s.configPath(username, gameID)
	return os.ReadFile(path)
}

func (s *StorageService) DeleteConfig(username, gameID string) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	path := s.configPath(username, gameID)
	return os.Remove(path)
}

func (s *StorageService) ListConfigs(username string) ([]string, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()

	userDir := s.userDir(username)
	entries, err := os.ReadDir(userDir)
	if err != nil {
		if os.IsNotExist(err) {
			return []string{}, nil
		}
		return nil, err
	}

	var gameIDs []string
	for _, entry := range entries {
		if !entry.IsDir() && strings.HasSuffix(entry.Name(), ".enc") {
			gameID := strings.TrimSuffix(entry.Name(), ".enc")
			gameIDs = append(gameIDs, gameID)
		}
	}

	return gameIDs, nil
}

func sanitizeFilename(name string) string {
	replacer := strings.NewReplacer(
		"/", "_",
		"\\", "_",
		"..", "_",
		":", "_",
		"*", "_",
		"?", "_",
		"\"", "_",
		"<", "_",
		">", "_",
		"|", "_",
	)
	return replacer.Replace(name)
}
