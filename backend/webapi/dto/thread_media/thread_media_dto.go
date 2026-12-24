package threadmediadto

type ThreadMediaResponse struct {
	MediaID uint   `json:"media_id"`
	URL     string `json:"url"`
	Width   int    `json:"width,omitempty"`
	Height  int    `json:"height,omitempty"`
}
