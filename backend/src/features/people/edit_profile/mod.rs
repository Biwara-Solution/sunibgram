use super::{
    following,
    person::{forget, user_not_found},
    rules::{check_bio, check_birthday, check_campus, check_name, check_username, username_taken},
    show_profile::Waits,
};
use crate::{
    app::App,
    platform::{
        error::{Error, Result, invalid, refused_by},
        files::{Place, check_image},
        http::{Form, Me},
        text,
    },
};
use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};

fn wait_for(code: &'static str, rule: &str, again: DateTime<Utc>) -> Error {
    invalid(code, format!("{rule}; try again on {}", text::day_in_words(again))).with("again_at", text::time(again))
}

pub(super) async fn update(State(app): State<App>, me: Me, form: Form) -> Result<Json<Value>> {
    // Everything is checked before anything is saved.
    let now = sqlx::query!(
        "SELECT u.name, u.user_name, p.faculty_location_id FROM users u JOIN user_profiles p ON p.user_id = u.user_id
        WHERE u.user_id = $1",
        me.id
    )
    .fetch_optional(&app.write)
    .await?
    .ok_or_else(user_not_found)?;
    let waits = Waits::read(&app, me.id).await?;

    let name = Some(form.text("name").trim()).filter(|name| !name.is_empty() && *name != now.name);
    if let Some(name) = name {
        check_name(name)?;
        if let Some(again) = waits.name {
            return Err(wait_for("name_wait", "display name can only be changed once every 7 days", again));
        }
    }
    let username = Some(form.text("username").trim()).filter(|name| !name.is_empty() && *name != now.user_name);
    if let Some(username) = username {
        check_username(username)?;
        if let Some(again) = waits.username {
            return Err(wait_for("username_wait", "username can only be changed once every 7 days", again));
        }
    }
    let campus = form.number("faculty_location_id")?.filter(|id| Some(*id) != now.faculty_location_id);
    if let Some(campus) = campus {
        check_campus(&app, campus).await?;
        if let Some(again) = waits.campus {
            return Err(wait_for("campus_wait", "campus can only be changed once every 6 months", again));
        }
    }
    // An empty bio clears it, so what counts is that the field was sent.
    let bio = form.sent("bio").map(str::trim);
    check_bio(bio.unwrap_or_default())?;
    let clear_birthday = form.text("clear_birthday") == "true";
    let birthday = match form.text("birthday_date") {
        day if clear_birthday || day.is_empty() => None,
        day => Some(text::read_date(day, "birthday_date")?),
    };
    if let Some(day) = birthday {
        check_birthday(day)?;
    }

    // None keeps the picture and an empty name takes it away.
    let clear = form.text("clear_avatar") == "true";
    let avatar = match form.file("avatar") {
        Some(_) if clear => {
            return Err(invalid("bad_request", "cannot upload avatar and clear_avatar simultaneously"));
        }
        Some(file) => {
            check_image(file)?;
            Some(app.files.store(Place::Avatar, file).await?)
        }
        None => clear.then(String::new),
    };
    let stored: Vec<String> = avatar.iter().filter(|name| !name.is_empty()).cloned().collect();

    let save = async {
        let mut change = app.write.begin().await?;
        sqlx::query!(
            "UPDATE users SET name = COALESCE($2, name), user_name = COALESCE($3, user_name),
                updated_at = now() WHERE user_id = $1",
            me.id,
            name,
            username
        )
        .execute(&mut *change)
        .await?;
        sqlx::query!(
            "UPDATE user_profiles SET bio = COALESCE($2, bio),
                birthday_date = CASE WHEN $3 THEN NULL ELSE COALESCE($4, birthday_date) END,
                faculty_location_id = COALESCE($5, faculty_location_id),
                avatar_object_name = COALESCE($6, avatar_object_name), updated_at = now() WHERE user_id = $1",
            me.id,
            bio,
            clear_birthday,
            birthday,
            campus,
            avatar
        )
        .execute(&mut *change)
        .await?;
        let campus = campus.map(|id| id.to_string());
        let old_campus = now.faculty_location_id.map(|id| id.to_string()).unwrap_or_default();
        for (field, old, new) in [
            ("name", &now.name, name),
            ("username", &now.user_name, username),
            ("faculty_location", &old_campus, campus.as_deref()),
        ] {
            if let Some(new) = new {
                sqlx::query!(
                    "INSERT INTO profile_field_changes (user_id, field, old_value, new_value) VALUES ($1, $2, $3, $4)",
                    me.id,
                    field,
                    old,
                    new
                )
                .execute(&mut *change)
                .await?;
            }
        }
        change.commit().await
    };
    if let Err(error) = save.await {
        app.files.drop(&stored).await;
        return Err(match refused_by(&error) {
            Some("uq_users_user_name") => username_taken(),
            _ => error.into(),
        });
    }
    forget(&app, &[me.id]).await;
    app.cache.forget_tags(&[following::found_by(me.id)]).await;
    if let Some(avatar) = avatar {
        // The profile is saved. That others see it later is no reason to call it failed.
        let _ = show_new_photo(&app, me.id, &avatar).await;
    }
    Ok(Json(json!({ "message": "profile updated successfully" })))
}

/// People with an open chat see the new photo at once.
async fn show_new_photo(app: &App, user: i64, avatar: &str) -> Result<()> {
    let mut people = sqlx::query_scalar!(
        "SELECT other.user_id FROM chat_room_members mine
        JOIN chat_rooms r ON r.room_id = mine.room_id AND r.type = 'private'
        JOIN chat_room_members other ON other.room_id = mine.room_id AND other.user_id <> $1
        WHERE mine.user_id = $1",
        user
    )
    .fetch_all(&app.read)
    .await?;
    people.push(user);
    let news = json!({ "user_id": user, "avatar_url": app.files.url(avatar) });
    app.live.send(&people, "user:profile_updated", news).await;
    Ok(())
}
