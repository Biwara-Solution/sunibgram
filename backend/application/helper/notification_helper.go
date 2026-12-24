package helper

import (
	"fmt"
	"log"
	"regexp"
	"strings"
	"sync"
	"time"

	userrepoiface "github.com/sunibgram/domain/repository/user"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
)

var mentionPattern = regexp.MustCompile(`@\[([a-zA-Z0-9_.]+)\|\d+\]|@([a-zA-Z0-9_.]+)`)

// tagAllPattern matches a bare "@all" mention (case-insensitive, word-bounded)
// used to tag every invitee of a community event.
var tagAllPattern = regexp.MustCompile(`(?i)(^|[^a-zA-Z0-9_.])@all([^a-zA-Z0-9_.]|$)`)

// HasTagAllMention reports whether content contains a bare "@all" mention.
func HasTagAllMention(content string) bool {
	return tagAllPattern.MatchString(content)
}

// At most this many notices are written at once. The rest wait, so a busy post never takes the
// database connections the pages need.
var notices = make(chan struct{}, 8)

var unsent sync.WaitGroup

// FinishNotices waits for the notices of requests that were already answered.
func FinishNotices(longest time.Duration) {
	done := make(chan struct{})
	go func() {
		unsent.Wait()
		close(done)
	}()
	select {
	case <-done:
	case <-time.After(longest):
		log.Print("stopped before every notice was saved")
	}
}

// How long to wait before each new try. A notice is saved in one step, so nobody gets it twice.
var tryAgainAfter = []time.Duration{time.Second, 5 * time.Second, 30 * time.Second}

// inBackground names the notice in the log, so a lost one can be found.
func inBackground(name string, send func() error) {
	unsent.Add(1)
	go func() {
		defer unsent.Done()
		for _, wait := range append(tryAgainAfter, 0) {
			err := tryOnce(name, send)
			if err == nil {
				return
			}
			log.Printf("notification not saved: %s: %v", name, err)
			time.Sleep(wait)
		}
	}()
}

func tryOnce(name string, send func() error) (err error) {
	notices <- struct{}{}
	defer func() {
		<-notices
		if r := recover(); r != nil {
			log.Printf("notification panic: %s: %v", name, r)
		}
	}()
	return send()
}

// Notify saves a notice after the request was answered.
func Notify(service notificationsvciface.INotificationService, kind string, senderID, referenceID uint, recipientIDs ...uint) {
	inBackground(fmt.Sprintf("%s %d from person %d", kind, referenceID, senderID), func() error { return service.Send(kind, senderID, referenceID, recipientIDs...) })
}

// NotifyAboutEvent saves the notices about a campus event after the request was answered.
func NotifyAboutEvent(service notificationsvciface.INotificationService, kind, eventID string) {
	inBackground(kind+" "+eventID, func() error { return service.SendAboutEvent(kind, eventID) })
}

// NotifyPostRemoved tells the author of a reported post that it was removed.
func NotifyPostRemoved(service notificationsvciface.INotificationService, reportID string) {
	inBackground("post removed, report "+reportID, func() error { return service.SendPostRemoved(reportID) })
}

// NotifyMentioned tells everyone whose @username is in the text. The people in told already got a
// notice about it.
func NotifyMentioned(service notificationsvciface.INotificationService, users userrepoiface.IUserRepository, kind string, senderID, referenceID uint, content string, told ...uint) {
	names := extractMentionUsernames(content)
	if len(names) == 0 {
		return
	}
	inBackground(fmt.Sprintf("%s %d from person %d", kind, referenceID, senderID), func() error {
		var ids []uint
	names:
		for _, name := range names {
			user, err := users.FindByUserName(name)
			if err != nil {
				continue // nobody has this name
			}
			for _, id := range told {
				if id == user.UserID {
					continue names
				}
			}
			ids = append(ids, user.UserID)
		}
		return service.Send(kind, senderID, referenceID, ids...)
	})
}

// extractMentionUsernames returns the de-duplicated lowercase usernames found in
// content (both @[username|id] and bare @username forms).
func extractMentionUsernames(content string) []string {
	matches := mentionPattern.FindAllStringSubmatch(content, -1)
	if len(matches) == 0 {
		return nil
	}
	seen := make(map[string]struct{}, len(matches))
	usernames := make([]string, 0, len(matches))
	for _, m := range matches {
		raw := m[1]
		if raw == "" {
			raw = m[2]
		}
		username := strings.ToLower(raw)
		if username == "all" {
			// "@all" is the tag-everyone token, not a real username; handled separately.
			continue
		}
		if _, ok := seen[username]; ok {
			continue
		}
		seen[username] = struct{}{}
		usernames = append(usernames, username)
	}
	return usernames
}
