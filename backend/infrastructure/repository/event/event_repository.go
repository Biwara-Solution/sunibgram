package eventrepo

import (
	"context"
	"errors"

	"github.com/google/uuid"
	"gorm.io/gorm"

	eventfacultylocationmodel "github.com/sunibgram/domain/model/event_faculty_location"
	eventreviewmodel "github.com/sunibgram/domain/model/event_review"
	facultylocationmodel "github.com/sunibgram/domain/model/faculty_location"
	threadmodel "github.com/sunibgram/domain/model/thread"
	eventrepoiface "github.com/sunibgram/domain/repository/event"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

// Events are few and found by a key or an index, so they are not cached.
type eventRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
	cache   *cache.Cache
}

func NewEventRepository(writeDB, readDB *gorm.DB, c *cache.Cache) eventrepoiface.IEventRepository {
	return &eventRepository{writeDB: writeDB, readDB: readDB, cache: c}
}

func (r *eventRepository) Save(event *threadmodel.Event, campusIDs []uint) error {
	return r.writeDB.Transaction(func(tx *gorm.DB) error {
		if err := tx.Create(event).Error; err != nil {
			return err
		}
		return setCampuses(tx, event.ID, campusIDs)
	})
}

func (r *eventRepository) FindByID(id string) (*threadmodel.Event, error) {
	var event threadmodel.Event
	if err := r.readDB.First(&event, "id = ?", id).Error; err != nil {
		return nil, err
	}
	return &event, nil
}

func (r *eventRepository) items(ctx context.Context, viewerID uint) *gorm.DB {
	return r.readDB.WithContext(ctx).Model(&threadmodel.Event{}).
		Joins("JOIN users organiser ON organiser.user_id = events.user_id").
		Joins("LEFT JOIN event_participants mine ON mine.event_id = events.id AND mine.user_id = ?", viewerID).
		Select(`events.*, CASE WHEN organiser.delete_after IS NULL THEN organiser.user_name ELSE '' END AS organiser_name, mine.user_id IS NOT NULL AS is_joined,
			CASE WHEN events.user_id = ? AND events.status IN ('revision', 'declined') THEN (
				SELECT v.note FROM event_reviews v WHERE v.event_id = events.id ORDER BY v.created_at DESC LIMIT 1) END AS review_note`, viewerID)
}

// notBlocked also hides the events of someone who leaves, but not the word that one is cancelled.
func notBlocked(q *gorm.DB, viewerID uint) *gorm.DB {
	return q.Where(`NOT EXISTS (SELECT 1 FROM user_blocks b
		WHERE (b.blocker_id = @v AND b.blocked_id = events.user_id) OR (b.blocker_id = events.user_id AND b.blocked_id = @v))`,
		map[string]any{"v": viewerID}).
		Where("(organiser.delete_after IS NULL OR events.status = 'cancelled')")
}

func (r *eventRepository) Find(ctx context.Context, id string, viewerID uint, isAdmin bool) (*threadmodel.EventItem, error) {
	q := r.items(ctx, viewerID).Where("events.id = ?", id)
	if !isAdmin {
		q = notBlocked(q, viewerID).
			Where("events.status = 'approved' OR (events.status = 'cancelled' AND mine.user_id IS NOT NULL) OR events.user_id = ?", viewerID)
	}
	var found []threadmodel.EventItem
	if err := q.Limit(1).Scan(&found).Error; err != nil {
		return nil, err
	}
	if len(found) == 0 {
		return nil, errors.New("event not found")
	}
	return &found[0], nil
}

func (r *eventRepository) List(ctx context.Context, viewerID uint, f threadmodel.EventFilter, page, limit int) ([]threadmodel.EventItem, error) {
	q := r.items(ctx, viewerID)
	switch {
	case f.Mine:
		q = q.Where("events.user_id = ? AND events.status <> 'cancelled'", viewerID)
	case f.Joined:
		q = notBlocked(q, viewerID).Where("mine.user_id IS NOT NULL AND events.status IN ('approved', 'cancelled')")
	default:
		q = notBlocked(q, viewerID).Where("events.status = 'approved'")
	}
	if f.Query != "" {
		pattern := infrarepoShared.LikePattern(f.Query)
		q = q.Where("events.title ILIKE ? OR events.location ILIKE ? OR events.description ILIKE ?", pattern, pattern, pattern)
	}
	if f.CampusID != 0 {
		q = q.Where(`EXISTS (SELECT 1 FROM event_faculty_locations a JOIN faculty_locations c ON c.id = a.faculty_location_id
			WHERE a.event_id = events.id AND (c.is_all_regions OR c.id = ?))`, f.CampusID)
	}
	order := "events.start_time, events.id"
	switch f.When {
	case threadmodel.EventsUpcoming:
		q = q.Where("events.start_time > now()")
	case threadmodel.EventsNow:
		q = q.Where("events.start_time <= now() AND events.end_time >= now()")
	case threadmodel.EventsPast:
		q, order = q.Where("events.end_time < now()"), "events.end_time DESC, events.id"
	default:
		order = `events.end_time < now(), CASE WHEN events.end_time < now()
			THEN -extract(epoch FROM events.start_time) ELSE extract(epoch FROM events.start_time) END, events.id`
	}
	events := []threadmodel.EventItem{}
	err := q.Order(order).Offset((page - 1) * limit).Limit(limit).Scan(&events).Error
	return events, err
}

func (r *eventRepository) FindAdmin(status, name string, page, limit int) ([]threadmodel.Event, int64, error) {
	q := r.readDB.Model(&threadmodel.Event{})
	if status != "" {
		q = q.Where("status = ?", status)
	}
	if name != "" {
		like := infrarepoShared.LikePattern(name)
		q = q.Where("title ILIKE ? OR user_id IN (SELECT user_id FROM users WHERE user_name ILIKE ?)", like, like)
	}
	q = q.Session(&gorm.Session{})

	var total int64
	if err := q.Count(&total).Error; err != nil {
		return nil, 0, err
	}

	var events []threadmodel.Event
	offset := (page - 1) * limit
	if err := q.Preload("User").Order("status <> 'pending', CASE WHEN status = 'pending' THEN created_at END, created_at DESC, id").Offset(offset).Limit(limit).Find(&events).Error; err != nil {
		return nil, 0, err
	}
	return events, total, nil
}

func (r *eventRepository) Update(event *threadmodel.Event, from string, campusIDs []uint) error {
	if err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		res := tx.Model(event).Where("status = ?", from).UpdateColumns(map[string]any{
			"title":              event.Title,
			"description":        event.Description,
			"location":           event.Location,
			"type":               event.Type,
			"start_time":         event.StartTime,
			"end_time":           event.EndTime,
			"status":             event.Status,
			"banner_object_name": event.BannerObjectName,
			"docs":               event.Docs,
			"updated_at":         gorm.Expr("NOW()"),
		})
		if res.Error != nil {
			return res.Error
		}
		if res.RowsAffected == 0 {
			return errors.New("the event changed while you were editing, open it again")
		}
		return setCampuses(tx, event.ID, campusIDs)
	}); err != nil {
		return err
	}
	r.forgetPosts(event.ID)
	return nil
}

func (r *eventRepository) Cancel(id string) error {
	return setStatus(r.writeDB, id, threadmodel.EventCancelled).Error
}

func setStatus(tx *gorm.DB, id, status string) *gorm.DB {
	return tx.Model(&threadmodel.Event{}).Where("id = ?", id).
		UpdateColumns(map[string]any{"status": status, "updated_at": gorm.Expr("NOW()")})
}

func (r *eventRepository) Review(id string, adminID uint, status, note string, from ...string) (bool, error) {
	var changed bool
	err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		res := setStatus(tx.Where("status IN ?", from), id, status)
		if changed = res.RowsAffected > 0; res.Error != nil || !changed {
			return res.Error
		}
		return tx.Omit("Event", "Admin").Create(&eventreviewmodel.EventReview{
			ID: uuid.NewString(), EventID: id, AdminID: adminID, Action: status, Note: note,
		}).Error
	})
	return changed, err
}

func (r *eventRepository) Delete(id string) error {
	ctx := context.Background()
	posts := infrarepoShared.RecentPosts(ctx, r.readDB, postsOfEvent, id)
	if err := r.writeDB.Delete(&threadmodel.Event{}, "id = ?", id).Error; err != nil {
		return err
	}
	infrarepoShared.ForgetPosts(ctx, r.cache, posts...)
	return nil
}

func setCampuses(tx *gorm.DB, eventID string, ids []uint) error {
	if len(ids) == 0 {
		return nil
	}
	if err := tx.Where("event_id = ?", eventID).Delete(&eventfacultylocationmodel.EventFacultyLocation{}).Error; err != nil {
		return err
	}
	rows := make([]eventfacultylocationmodel.EventFacultyLocation, len(ids))
	for i, id := range ids {
		rows[i] = eventfacultylocationmodel.EventFacultyLocation{EventID: eventID, FacultyLocationID: id}
	}
	return tx.Create(&rows).Error
}

func (r *eventRepository) FindAudienceByEventIDs(eventIDs []string) (map[string][]facultylocationmodel.FacultyLocation, error) {
	out := map[string][]facultylocationmodel.FacultyLocation{}
	if len(eventIDs) == 0 {
		return out, nil
	}
	type audienceRow struct {
		EventID      string
		ID           uint
		Name         string
		Address      string
		Region       string
		IsAllRegions bool
		SortOrder    int
	}
	var rows []audienceRow
	if err := r.readDB.
		Table("event_faculty_locations efl").
		Select("efl.event_id, fl.id, fl.name, fl.address, fl.region, fl.is_all_regions, fl.sort_order").
		Joins("JOIN faculty_locations fl ON fl.id = efl.faculty_location_id").
		Where("efl.event_id IN ?", eventIDs).
		Order("fl.sort_order ASC, fl.region ASC, fl.name ASC").
		Scan(&rows).Error; err != nil {
		return nil, err
	}
	for _, rw := range rows {
		out[rw.EventID] = append(out[rw.EventID], facultylocationmodel.FacultyLocation{
			ID:           rw.ID,
			Name:         rw.Name,
			Address:      rw.Address,
			Region:       rw.Region,
			IsAllRegions: rw.IsAllRegions,
			SortOrder:    rw.SortOrder,
		})
	}
	return out, nil
}

func (r *eventRepository) IsThreadInEvent(eventID string, threadID uint) (bool, error) {
	var count int64
	err := r.readDB.Raw(`
		SELECT COUNT(*) FROM threads t
		WHERE t.thread_id = ?
		AND EXISTS (
			SELECT 1 FROM thread_events te
			WHERE te.event_id = ?
			AND te.thread_id IN (t.thread_id, CASE WHEN t.type = 'REPOST' THEN t.original_thread_id ELSE 0 END, COALESCE(t.root_id, 0), COALESCE(t.parent_id, 0))
		)
	`, threadID, eventID).Scan(&count).Error
	return count > 0, err
}

const postsOfEvent = "thread_id IN (SELECT thread_id FROM thread_events WHERE event_id = ?)"

// forgetPosts drops the cached posts that show the name of this event.
func (r *eventRepository) forgetPosts(id string) {
	infrarepoShared.ForgetRecentPosts(context.Background(), r.readDB, r.cache,
		postsOfEvent, id)
}
