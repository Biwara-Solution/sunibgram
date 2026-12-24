package middleware

import (
	"io"
	"strings"
	"time"

	"github.com/gofiber/fiber/v2"
)

const (
	maxBody   = 1 << 20
	maxUpload = 25 << 20
	// Enough for the largest file on a slow phone connection.
	uploadTime = 3 * time.Minute
)

// Uploads lets a request in before its body has arrived, so the sign-in check comes first and
// strangers cannot fill the disk. It needs StreamRequestBody and DisablePreParseMultipartForm.
func Uploads(c *fiber.Ctx) error {
	file := strings.HasPrefix(c.Get(fiber.HeaderContentType), fiber.MIMEMultipartForm)
	limit := maxBody
	if file {
		limit = maxUpload
	}
	size := c.Request().Header.ContentLength()
	if size == -1 { // sent in chunks, so the size is unknown
		if rest := c.Context().RequestBodyStream(); rest != nil {
			_, _ = io.CopyN(io.Discard, rest, maxBody) // or a small sender sees a broken connection
		}
		c.Context().SetConnectionClose()
		return c.Status(fiber.StatusLengthRequired).JSON(fiber.Map{"message": "content length is required"})
	}
	if size > limit {
		c.Context().SetConnectionClose()
		return c.Status(fiber.StatusRequestEntityTooLarge).JSON(fiber.Map{"message": "file is too large"})
	}
	if file {
		_ = c.Context().Conn().SetReadDeadline(time.Now().Add(uploadTime))
	}
	err := c.Next()
	// What a refused request still sends is thrown away. The browser then gets the answer instead
	// of a broken connection, and the rest is not read as the next request.
	if rest := c.Context().RequestBodyStream(); rest != nil {
		if _, broken := io.Copy(io.Discard, rest); broken != nil {
			c.Context().SetConnectionClose()
		}
	}
	return err
}
