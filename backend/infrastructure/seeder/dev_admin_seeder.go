package seeder

import (
	"fmt"
	"log"
	"time"

	"github.com/google/uuid"
	"gorm.io/gorm"

	feedbackmodel "github.com/sunibgram/domain/model/feedback"
	notificationmodel "github.com/sunibgram/domain/model/notification"
	ordermodel "github.com/sunibgram/domain/model/order"
	premiumsubscriptionmodel "github.com/sunibgram/domain/model/premium_subscription"
	reportmodel "github.com/sunibgram/domain/model/report"
	threadmodel "github.com/sunibgram/domain/model/thread"
	usermodel "github.com/sunibgram/domain/model/user"
	violationmodel "github.com/sunibgram/domain/model/violation"
)

type demoOrder struct {
	User    string
	Amount  int64
	Status  string
	Payment string
	DaysAgo int
}

var demoOrders = []demoOrder{
	{"devin.hi", 29000, "PAID", "gopay", 20},
	{"bella.hi", 29000, "PAID", "qris", 12},
	{"dina.hi", 29000, "PAID", "bank_transfer", 8},
	{"hana.hi", 29000, "PENDING", "", 1},
	{"jihan.hi", 29000, "PENDING", "", 0},
	{"aldi.hi", 29000, "CANCELLED", "qris", 15},
	{"eko.hi", 29000, "CANCELLED", "gopay", 6},
	{"irfan.hi", 29000, "PAID", "qris", 3},
}

type demoFeedback struct {
	User   string
	Type   string
	Status string
	Title  string
	Body   string
}

var demoFeedbacks = []demoFeedback{
	{"aldi.hi", feedbackmodel.TypeFeatureRequest, feedbackmodel.StatusPlanned, "Dark mode scheduling", "Would be great to switch to dark mode automatically at night."},
	{"bella.hi", feedbackmodel.TypeBug, feedbackmodel.StatusInProgress, "Image upload preview flickers", "When attaching 4 images the preview grid flickers for a second."},
	{"hana.hi", feedbackmodel.TypeFeatureRequest, feedbackmodel.StatusOpen, "Draft threads", "Let me save a thread as a draft before posting."},
	{"eko.hi", feedbackmodel.TypeBug, feedbackmodel.StatusResolved, "Notification badge not clearing", "Badge stays after opening the notification page."},
	{"fira.hi", feedbackmodel.TypeFeatureRequest, feedbackmodel.StatusRejected, "Anonymous posting", "Allow posting without showing my username."},
	{"gilang.hi", feedbackmodel.TypeFeatureRequest, feedbackmodel.StatusOpen, "Photo albums on profile", "A dedicated album tab for photography posts."},
}

var demoReportReasons = []struct {
	Reporter  string
	Violation string
	Status    string
	Text      string
}{
	{"chermiese", "Spam", reportmodel.ReportStatusPending, "Posts the same promo link every hour."},
	{"dina.hi", "Misinformation", reportmodel.ReportStatusPending, "Claims the exam schedule was moved, which is not true."},
	{"caesar.hi", "Harassment", reportmodel.ReportStatusReviewed, "Keeps mocking my replies under every thread."},
	{"fira.hi", "Spam", reportmodel.ReportStatusResolved, "Mass-tagging users in unrelated threads."},
	{"hana.hi", "Other", reportmodel.ReportStatusRejected, "I just disagree with this opinion."},
	{"jihan.hi", "Copyright Infringement", reportmodel.ReportStatusPending, "Reposted a paid course material without credit."},
}

// seedDevAdminData adds moderation, billing, feedback and notification demo rows
// that the admin dashboard and notification page need to look populated.
func seedDevAdminData(db *gorm.DB, users map[string]usermodel.User) {
	var existing int64
	db.Model(&ordermodel.Order{}).Count(&existing)
	if existing > 0 {
		return
	}
	now := time.Now()

	for i, o := range demoOrders {
		u, ok := users[o.User]
		if !ok {
			continue
		}
		at := now.AddDate(0, 0, -o.DaysAgo)
		order := ordermodel.Order{
			OrderID: fmt.Sprintf("SUNIB-PREMIUM-%04d", 1000+i), UserID: u.UserID, Amount: o.Amount,
			Purpose: "PREMIUM", Status: o.Status, PaymentType: o.Payment, CreatedAt: at, UpdatedAt: at,
		}
		if err := db.Create(&order).Error; err != nil {
			log.Printf("dev admin seeder: order failed: %v", err)
			continue
		}
		if o.Status == "PAID" {
			db.Model(&usermodel.User{}).Where("user_id = ?", u.UserID).Update("is_premium", true)
			db.Create(&premiumsubscriptionmodel.PremiumSubscription{
				UserID: u.UserID, SubscriptionStartDate: at, SubscriptionEndDate: at.AddDate(0, 1, 0),
			})
		}
	}

	for i, f := range demoFeedbacks {
		u, ok := users[f.User]
		if !ok {
			continue
		}
		at := now.AddDate(0, 0, -(i + 1))
		db.Create(&feedbackmodel.Feedback{
			UserID: u.UserID, Type: f.Type, Status: f.Status, Title: f.Title, Body: f.Body, CreatedAt: at, UpdatedAt: at,
		})
	}

	var posts []threadmodel.Thread
	db.Where("type = ?", threadmodel.ThreadTypePost).Order("thread_id").Limit(40).Find(&posts)
	if len(posts) == 0 {
		return
	}

	for i, r := range demoReportReasons {
		reporter, ok := users[r.Reporter]
		if !ok {
			continue
		}
		var v violationmodel.Violation
		if err := db.Where("name = ?", r.Violation).First(&v).Error; err != nil {
			continue
		}
		target := posts[(i*5+3)%len(posts)]
		if target.UserID == reporter.UserID {
			target = posts[(i*5+4)%len(posts)]
		}
		tid, uid := target.ThreadID, target.UserID
		at := now.Add(-time.Duration(i+1) * 9 * time.Hour)
		db.Create(&reportmodel.Report{
			ID: uuid.New(), ReporterID: reporter.UserID, ReportedPostID: &tid, ReportedUserID: &uid,
			ViolationID: v.ID, Explanation: r.Text, Status: r.Status, CreatedAt: at, UpdatedAt: at,
		})
	}

	// Notifications for the first demo user (the account used for user screenshots).
	recipient, ok := users["devin.hi"]
	if !ok {
		return
	}
	senders := []string{"bella.hi", "aldi.hi", "chermiese", "dina.hi", "irfan.hi", "hana.hi", "gilang.hi", "eko.hi"}
	var own []threadmodel.Thread
	db.Where("user_id = ? AND type = ?", recipient.UserID, threadmodel.ThreadTypePost).Limit(5).Find(&own)
	for i, name := range senders {
		s, ok := users[name]
		if !ok {
			continue
		}
		n := notificationmodel.Notification{
			SenderUserID: s.UserID, RecipientUserID: recipient.UserID,
			CreatedAt: now.Add(-time.Duration(i+1) * 47 * time.Minute),
		}
		if i%2 == 0 || len(own) == 0 {
			n.Type, n.Message, n.ReferenceID = "follow", "started following you", &s.UserID
		} else {
			ref := own[i%len(own)].ThreadID
			n.Type, n.Message, n.ReferenceID = "like", "liked your thread", &ref
		}
		db.Create(&n)
	}
	log.Println("dev admin seeder: orders, feedback, reports, notifications seeded")
}
