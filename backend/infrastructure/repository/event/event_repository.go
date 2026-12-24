package eventrepo

import (
	"context"
	"errors"
	"fmt"
	"strings"
	"time"

	"gorm.io/gorm"

	eventfacultylocationmodel "github.com/sunibgram/domain/model/event_faculty_location"
	facultylocationmodel "github.com/sunibgram/domain/model/faculty_location"
	threadmodel "github.com/sunibgram/domain/model/thread"
	eventrepoiface "github.com/sunibgram/domain/repository/event"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

type eventRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
	cache   *cache.Cache
	ttl     time.Duration
}

type cachedEvents struct {
	Trending []threadmodel.Event
	Running  []threadmodel.Event
	Future   []threadmodel.Event
	Past     []threadmodel.Event
}

func NewEventRepository(writeDB, readDB *gorm.DB, c *cache.Cache) eventrepoiface.IEventRepository {
	return &eventRepository{writeDB: writeDB, readDB: readDB, cache: c, ttl: cache.DefaultTTL}
}

func eventListKey(limit int) string {
	return fmt.Sprintf("event:list:limit:%d", limit)
}

func eventApprovedListKey(limit int, locationID *uint, region string) string {
	loc := "0"
	if locationID != nil {
		loc = fmt.Sprintf("%d", *locationID)
	}
	return fmt.Sprintf("event:approved:list:limit:%d:loc:%s:region:%s", limit, loc, region)
}

// audienceFilter builds the EXISTS predicate restricting events to those whose
// region audience includes the given campus/region — "All Regions" events always
// match. Returns ("", nil) when no filter is requested.
func audienceFilter(locationID *uint, region string) (string, []any) {
	if locationID == nil && strings.TrimSpace(region) == "" {
		return "", nil
	}
	conds := []string{"fl.is_all_regions = TRUE"}
	args := []any{}
	if locationID != nil {
		conds = append(conds, "fl.id = ?")
		args = append(args, *locationID)
	}
	if r := strings.TrimSpace(region); r != "" {
		conds = append(conds, "fl.region = ?")
		args = append(args, r)
	}
	clause := fmt.Sprintf(`EXISTS (
		SELECT 1 FROM event_faculty_locations efl
		JOIN faculty_locations fl ON fl.id = efl.faculty_location_id
		WHERE efl.event_id = events.id AND (%s)
	)`, strings.Join(conds, " OR "))
	return clause, args
}

func eventPendingListKey(limit int) string {
	return fmt.Sprintf("event:pending:list:limit:%d", limit)
}

func eventTopRunningFutureKey(limit int) string {
	return fmt.Sprintf("event:top:running-future:limit:%d", limit)
}

func (r *eventRepository) Save(event *threadmodel.Event) error {
	if err := r.writeDB.Create(event).Error; err != nil {
		return err
	}
	r.invalidateLists()
	return nil
}

func (r *eventRepository) FindByID(id string) (*threadmodel.Event, error) {
	ctx := context.Background()
	key := infrarepoShared.EventIDKey(id)
	var event threadmodel.Event
	if r.cache != nil {
		if err := r.cache.Get(ctx, key, &event); err == nil {
			return &event, nil
		}
	}
	if err := r.readDB.First(&event, "id = ?", id).Error; err != nil {
		return nil, err
	}
	if r.cache != nil {
		_ = r.cache.Set(ctx, key, event, r.ttl)
	}
	return &event, nil
}

func (r *eventRepository) FindGrouped(limit int) ([]threadmodel.Event, []threadmodel.Event, []threadmodel.Event, error) {
	ctx := context.Background()
	key := eventListKey(limit)
	var result cachedEvents
	if r.cache != nil {
		if err := r.cache.Get(ctx, key, &result); err == nil {
			return result.Trending, result.Running, result.Future, nil
		}
	}

	var trending []threadmodel.Event
	if err := r.readDB.
		Order("(week_thread_count * 3 + week_like_count + week_repost_count * 2 + week_share_count * 3) DESC, start_time ASC").
		Limit(limit).
		Find(&trending).Error; err != nil {
		return nil, nil, nil, err
	}

	now := time.Now().UTC()
	var running []threadmodel.Event
	if err := r.readDB.
		Where("start_time <= ? AND end_time >= ?", now, now).
		Order("start_time ASC").
		Limit(limit).
		Find(&running).Error; err != nil {
		return nil, nil, nil, err
	}

	var future []threadmodel.Event
	if err := r.readDB.
		Where("start_time > ?", now).
		Order("start_time ASC").
		Limit(limit).
		Find(&future).Error; err != nil {
		return nil, nil, nil, err
	}

	result = cachedEvents{Trending: trending, Running: running, Future: future}
	if r.cache != nil {
		if err := r.cache.Set(ctx, key, result, r.ttl); err == nil {
			r.cache.RegisterCacheKey(ctx, infrarepoShared.EventListsTag(), key)
		}
	}
	return result.Trending, result.Running, result.Future, nil
}

func (r *eventRepository) FindGroupedApproved(limit int, locationID *uint, region string) ([]threadmodel.Event, []threadmodel.Event, []threadmodel.Event, []threadmodel.Event, error) {
	ctx := context.Background()
	key := eventApprovedListKey(limit, locationID, region)
	var result cachedEvents
	if r.cache != nil {
		if err := r.cache.Get(ctx, key, &result); err == nil {
			return result.Trending, result.Running, result.Future, result.Past, nil
		}
	}

	audClause, audArgs := audienceFilter(locationID, region)
	// base applies the approved filter plus the optional audience predicate to a
	// fresh query, so each band shares the same scoping.
	base := func() *gorm.DB {
		q := r.readDB.Model(&threadmodel.Event{}).Where("status = ?", "approved")
		if audClause != "" {
			q = q.Where(audClause, audArgs...)
		}
		return q
	}

	var trending []threadmodel.Event
	if err := base().
		Order("(week_thread_count * 3 + week_like_count + week_repost_count * 2 + week_share_count * 3) DESC, start_time ASC").
		Limit(limit).
		Find(&trending).Error; err != nil {
		return nil, nil, nil, nil, err
	}

	now := time.Now().UTC()
	var running []threadmodel.Event
	if err := base().
		Where("start_time <= ? AND end_time >= ?", now, now).
		Order("start_time ASC").
		Limit(limit).
		Find(&running).Error; err != nil {
		return nil, nil, nil, nil, err
	}

	var future []threadmodel.Event
	if err := base().
		Where("start_time > ?", now).
		Order("start_time ASC").
		Limit(limit).
		Find(&future).Error; err != nil {
		return nil, nil, nil, nil, err
	}

	var past []threadmodel.Event
	if err := base().
		Where("end_time < ?", now).
		Order("end_time DESC").
		Limit(limit).
		Find(&past).Error; err != nil {
		return nil, nil, nil, nil, err
	}

	result = cachedEvents{Trending: trending, Running: running, Future: future, Past: past}
	if r.cache != nil {
		if err := r.cache.Set(ctx, key, result, r.ttl); err == nil {
			r.cache.RegisterCacheKey(ctx, infrarepoShared.EventListsTag(), key)
		}
	}
	return result.Trending, result.Running, result.Future, result.Past, nil
}

func (r *eventRepository) FindTopRunningOrFuture(limit int) ([]threadmodel.Event, error) {
	ctx := context.Background()
	key := eventTopRunningFutureKey(limit)
	var events []threadmodel.Event
	if r.cache != nil {
		if err := r.cache.Get(ctx, key, &events); err == nil {
			return events, nil
		}
	}

	const trendingOrder = "(week_thread_count * 3 + week_like_count + week_repost_count * 2 + week_share_count * 3) DESC, start_time ASC"
	now := time.Now().UTC()

	var running []threadmodel.Event
	if err := r.readDB.
		Where("status = ?", "approved").
		Where("start_time <= ? AND end_time >= ?", now, now).
		Order(trendingOrder).
		Limit(limit).
		Find(&running).Error; err != nil {
		return nil, err
	}

	events = running
	// Fill the remaining slots with upcoming (future) events when fewer than
	// `limit` events are running today.
	if len(events) < limit {
		var future []threadmodel.Event
		if err := r.readDB.
			Where("status = ?", "approved").
			Where("start_time > ?", now).
			Order(trendingOrder).
			Limit(limit - len(events)).
			Find(&future).Error; err != nil {
			return nil, err
		}
		events = append(events, future...)
	}

	if r.cache != nil {
		if err := r.cache.Set(ctx, key, events, r.ttl); err == nil {
			r.cache.RegisterCacheKey(ctx, infrarepoShared.EventListsTag(), key)
		}
	}
	return events, nil
}

func (r *eventRepository) Search(ctx context.Context, query string, page, limit int) ([]threadmodel.Event, error) {
	pattern := infrarepoShared.LikePattern(query)
	events := []threadmodel.Event{}
	err := r.readDB.WithContext(ctx).
		Where("status = 'approved' AND (title ILIKE ? OR location ILIKE ? OR description ILIKE ?)", pattern, pattern, pattern).
		Order("end_time < now(), CASE WHEN end_time < now() THEN -extract(epoch FROM start_time) ELSE extract(epoch FROM start_time) END, id").
		Offset((page - 1) * limit).Limit(limit).Find(&events).Error
	return events, err
}

func (r *eventRepository) FindPending(limit int) ([]threadmodel.Event, error) {
	ctx := context.Background()
	key := eventPendingListKey(limit)
	var events []threadmodel.Event
	if r.cache != nil {
		if err := r.cache.Get(ctx, key, &events); err == nil {
			return events, nil
		}
	}

	if err := r.readDB.
		Where("status = ?", "pending").
		Order("created_at DESC").
		Limit(limit).
		Find(&events).Error; err != nil {
		return nil, err
	}

	if r.cache != nil {
		if err := r.cache.Set(ctx, key, events, r.ttl); err == nil {
			r.cache.RegisterCacheKey(ctx, infrarepoShared.EventListsTag(), key)
		}
	}
	return events, nil
}

func (r *eventRepository) FindAdmin(status, name string, page, limit int) ([]threadmodel.Event, int64, error) {
	q := r.readDB.Model(&threadmodel.Event{})
	if status != "" {
		q = q.Where("status = ?", status)
	}
	if name != "" {
		q = q.Where("LOWER(title) LIKE ?", "%"+strings.ToLower(name)+"%")
	}

	var total int64
	if err := q.Count(&total).Error; err != nil {
		return nil, 0, err
	}

	var events []threadmodel.Event
	offset := (page - 1) * limit
	if err := q.Order("created_at DESC").Offset(offset).Limit(limit).Find(&events).Error; err != nil {
		return nil, 0, err
	}
	return events, total, nil
}

func (r *eventRepository) FindByUserID(userID uint, status, name string, page, limit int) ([]threadmodel.Event, int64, error) {
	q := r.readDB.Model(&threadmodel.Event{}).Where("user_id = ?", userID)
	if status != "" {
		q = q.Where("status = ?", status)
	}
	if name != "" {
		q = q.Where("LOWER(title) LIKE ?", "%"+strings.ToLower(name)+"%")
	}

	var total int64
	if err := q.Count(&total).Error; err != nil {
		return nil, 0, err
	}

	var events []threadmodel.Event
	offset := (page - 1) * limit
	if err := q.Order("created_at DESC").Offset(offset).Limit(limit).Find(&events).Error; err != nil {
		return nil, 0, err
	}
	return events, total, nil
}

func (r *eventRepository) Update(event *threadmodel.Event) error {
	if err := r.writeDB.Model(event).UpdateColumns(map[string]any{
		"user_id":                event.UserID,
		"title":                  event.Title,
		"description":            event.Description,
		"location":               event.Location,
		"type":                   event.Type,
		"start_time":             event.StartTime,
		"end_time":               event.EndTime,
		"status":                 event.Status,
		"banner_object_name":     event.BannerObjectName,
		"attachment_object_name": event.AttachmentObjectName,
		"docs":                   event.Docs,
		"updated_at":             gorm.Expr("NOW()"),
	}).Error; err != nil {
		return err
	}
	r.invalidateEvent(event.ID)
	r.invalidateEventThreadCaches(event.ID)
	return nil
}

func (r *eventRepository) UpdateStatus(id, status string) error {
	if err := r.writeDB.Model(&threadmodel.Event{}).
		Where("id = ?", id).
		UpdateColumns(map[string]any{
			"status":     status,
			"updated_at": gorm.Expr("NOW()"),
		}).Error; err != nil {
		return err
	}
	r.invalidateEvent(id)
	return nil
}

func (r *eventRepository) Delete(id string) error {
	r.invalidateEventThreadCaches(id)
	if err := r.writeDB.Delete(&threadmodel.Event{}, "id = ?", id).Error; err != nil {
		return err
	}
	r.invalidateEvent(id)
	return nil
}

func (r *eventRepository) ReplaceAudience(eventID string, locationIDs []uint) error {
	if err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		if err := tx.Where("event_id = ?", eventID).
			Delete(&eventfacultylocationmodel.EventFacultyLocation{}).Error; err != nil {
			return err
		}
		seen := map[uint]bool{}
		rows := make([]eventfacultylocationmodel.EventFacultyLocation, 0, len(locationIDs))
		for _, id := range locationIDs {
			if id == 0 || seen[id] {
				continue
			}
			seen[id] = true
			rows = append(rows, eventfacultylocationmodel.EventFacultyLocation{EventID: eventID, FacultyLocationID: id})
		}
		if len(rows) == 0 {
			return nil
		}
		return tx.Create(&rows).Error
	}); err != nil {
		return err
	}
	r.invalidateEvent(eventID)
	return nil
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
			AND te.thread_id IN (t.thread_id, COALESCE(t.original_thread_id, 0), COALESCE(t.root_id, 0), COALESCE(t.parent_id, 0))
		)
	`, threadID, eventID).Scan(&count).Error
	return count > 0, err
}

func (r *eventRepository) PatchEventCounterByThreadID(ctx context.Context, threadID uint, column string, delta int) error {
	if delta == 0 {
		return nil
	}

	var event threadmodel.ThreadEvent
	if err := r.readDB.WithContext(ctx).Select("event_id").Where("thread_id = ?", threadID).First(&event).Error; err != nil {
		if !errors.Is(err, gorm.ErrRecordNotFound) {
			return err
		}
		var thread threadmodel.Thread
		if err := r.readDB.WithContext(ctx).Select("root_id", "parent_id", "original_thread_id").Where("thread_id = ?", threadID).First(&thread).Error; err != nil {
			return err
		}
		if thread.RootID != nil {
			threadID = *thread.RootID
		} else if thread.ParentID != nil {
			threadID = *thread.ParentID
		} else if thread.OriginalThreadID != nil {
			threadID = *thread.OriginalThreadID
		} else {
			return nil
		}
		if err := r.readDB.WithContext(ctx).Select("event_id").Where("thread_id = ?", threadID).First(&event).Error; err != nil {
			if errors.Is(err, gorm.ErrRecordNotFound) {
				return nil
			}
			return err
		}
	}
	if event.EventID == "" {
		return nil
	}

	updates := map[string]any{
		column: gorm.Expr("GREATEST("+column+" + ?, 0)", delta),
	}
	switch column {
	case "thread_count":
		updates["week_thread_count"] = gorm.Expr("GREATEST(week_thread_count + ?, 0)", delta)
	case "like_count":
		updates["week_like_count"] = gorm.Expr("GREATEST(week_like_count + ?, 0)", delta)
	case "repost_count":
		updates["week_repost_count"] = gorm.Expr("GREATEST(week_repost_count + ?, 0)", delta)
	case "share_count":
		updates["week_share_count"] = gorm.Expr("GREATEST(week_share_count + ?, 0)", delta)
	case "week_thread_count", "week_like_count", "week_repost_count", "week_share_count":
	default:
		return nil
	}

	if err := r.writeDB.WithContext(ctx).Model(&threadmodel.Event{}).
		Where("id = ?", event.EventID).
		UpdateColumns(updates).Error; err != nil {
		return err
	}
	infrarepoShared.InvalidateEventCounterCaches(r.cache, event.EventID)
	return nil
}

func (r *eventRepository) invalidateLists() {
	if r.cache == nil {
		return
	}
	ctx := context.Background()
	// infrarepoShared.EventListsTag covers event:list/approved:list/pending:list at every Set
	// site (FindGrouped, FindGroupedApproved, FindPending).
	_ = r.cache.InvalidateTag(ctx, infrarepoShared.EventListsTag())
}

func (r *eventRepository) invalidateEvent(id string) {
	if r.cache == nil {
		return
	}
	ctx := context.Background()
	_ = r.cache.Delete(ctx, infrarepoShared.EventIDKey(id))
	_ = r.cache.InvalidateTag(ctx, infrarepoShared.EventListsTag())
}

func (r *eventRepository) invalidateEventThreadCaches(id string) {
	infrarepoShared.ForgetRecentPosts(context.Background(), r.readDB, r.cache,
		"thread_id IN (SELECT thread_id FROM thread_events WHERE event_id = ?)", id)
}
