package middleware

import (
	"bufio"
	"bytes"
	"fmt"
	"io"
	"mime/multipart"
	"net"
	"net/http"
	"testing"

	"github.com/gofiber/fiber/v2"
)

func TestUploads(t *testing.T) {
	app := fiber.New(fiber.Config{StreamRequestBody: true, DisablePreParseMultipartForm: true, DisableStartupMessage: true})
	app.Use(Uploads)
	app.Post("/", func(c *fiber.Ctx) error {
		if c.Get("Authorization") == "" {
			return c.SendStatus(fiber.StatusUnauthorized)
		}
		if c.Get("Content-Type") == "application/json" {
			return c.SendString(fmt.Sprint(len(c.Body())))
		}
		header, err := c.FormFile("file")
		if err != nil {
			return err
		}
		file, err := header.Open()
		if err != nil {
			return err
		}
		defer file.Close()
		n, _ := io.Copy(io.Discard, file)
		return c.SendString(fmt.Sprint(c.FormValue("text"), n))
	})
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	go app.Listener(listener)
	defer app.Shutdown()
	conn, err := net.Dial("tcp", listener.Addr().String())
	if err != nil {
		t.Fatal(err)
	}
	defer func() { conn.Close() }()
	answers := bufio.NewReader(conn)

	form := func(size int) (*bytes.Buffer, string) {
		var b bytes.Buffer
		w := multipart.NewWriter(&b)
		w.WriteField("text", "hi")
		part, _ := w.CreateFormFile("file", "a.jpg")
		part.Write(make([]byte, size))
		w.Close()
		return &b, w.FormDataContentType()
	}
	// All on one connection, so a request that leaves bytes behind breaks the next one.
	send := func(name string, body io.Reader, kind string, signedIn bool, status int, want string) {
		t.Helper()
		req, _ := http.NewRequest("POST", "http://test/", body)
		req.Header.Set("Content-Type", kind)
		if signedIn {
			req.Header.Set("Authorization", "x")
		}
		if err := req.Write(conn); err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		res, err := http.ReadResponse(answers, req)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		got, _ := io.ReadAll(res.Body)
		if res.StatusCode != status || (want != "" && string(got) != want) {
			t.Errorf("%s: %d %s, want %d %s", name, res.StatusCode, got, status, want)
		}
	}
	big, kind := form(5 << 20)
	send("signed out", big, kind, false, 401, "")
	big, kind = form(5 << 20)
	send("signed in", big, kind, true, 200, fmt.Sprint("hi", 5<<20))
	send("long text, signed out", bytes.NewReader(make([]byte, 900<<10)), "application/json", false, 401, "")
	small, kind := form(100)
	send("small", small, kind, true, 200, "hi100")
	send("long text", bytes.NewReader(make([]byte, 900<<10)), "application/json", true, 200, fmt.Sprint(900<<10))
	send("chunked", io.MultiReader(bytes.NewReader([]byte("x"))), "application/json", true, 411, "")

	conn2, _ := net.Dial("tcp", listener.Addr().String())
	defer conn2.Close()
	fmt.Fprintf(conn2, "POST / HTTP/1.1\r\nHost: test\r\nContent-Type: application/json\r\nContent-Length: %d\r\n\r\n%s", 2<<20, make([]byte, 8<<10))
	res, err := http.ReadResponse(bufio.NewReader(conn2), nil)
	if err != nil || res.StatusCode != 413 {
		t.Errorf("too large: %v %v", res, err)
	}
}
