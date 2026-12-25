use super::{
    account::{NewAccount, add_account, has_email, has_username},
    code::{self, Kind},
    rules::{check_email, check_password, check_twice, clean_email, email_taken},
    sign_in::open_session,
};
use crate::{
    app::App,
    features::people::rules::{
        check_bio, check_birthday, check_campus, check_faculty, check_name, check_username, username_taken,
    },
    platform::{
        error::{Result, invalid},
        files::{Place, check_image},
        http::Form,
        session, text,
    },
};
use axum::{Json, extract::State, http::StatusCode};
use axum_extra::extract::cookie::CookieJar;
use serde_json::{Value, json};

pub(super) async fn register(
    State(app): State<App>,
    jar: CookieJar,
    form: Form,
) -> Result<(StatusCode, CookieJar, Json<Value>)> {
    let needed =
        |name: &'static str| form.number(name)?.ok_or_else(|| invalid("bad_request", format!("{name} is required")));
    let email = clean_email(form.text("email"));
    let (name, username) = (form.text("name").trim(), form.text("username").trim());
    let (password, bio) = (form.text("password"), form.text("bio").trim());
    let gender = form.text("gender").trim().to_lowercase();
    let birthday = match form.text("birthday_date") {
        "" => None,
        day => Some(text::read_date(day, "birthday_date")?),
    };
    let (faculty, campus) = (needed("faculty_id")?, needed("faculty_location_id")?);

    check_twice(password, form.text("confirm_password"))?;
    check_name(name)?;
    check_username(username)?;
    check_email(&email)?;
    check_password(password)?;
    if form.text("terms_accepted") != "true" {
        return Err(invalid("terms_required", "you must accept the terms and conditions"));
    }
    if !matches!(gender.as_str(), "male" | "female" | "other" | "prefer_not_to_say") {
        return Err(invalid("bad_request", "gender must be one of: male, female, other, prefer_not_to_say"));
    }
    if let Some(day) = birthday {
        check_birthday(day)?;
    }
    check_bio(bio)?;
    check_faculty(&app, faculty).await?;
    check_campus(&app, campus).await?;
    let (avatar, banner) = (form.file("avatar"), form.file("banner"));
    for photo in [avatar, banner].into_iter().flatten() {
        check_image(photo)?;
    }
    code::confirm(&app, &email, form.text("code"), Kind::Register).await?;
    if has_email(&app, &email).await? {
        return Err(email_taken());
    }
    if has_username(&app, username).await? {
        return Err(username_taken());
    }

    let password = session::hash_password(password).await?;
    // The photos first: a slow upload must not hold a transaction open.
    let mut stored = Vec::new();
    for (place, photo) in [(Place::Avatar, avatar), (Place::Banner, banner)] {
        let name = match photo {
            None => String::new(),
            Some(photo) => match app.files.store(place, photo).await {
                Ok(name) => name,
                Err(error) => {
                    app.files.drop(&stored).await;
                    return Err(error);
                }
            },
        };
        stored.push(name);
    }
    let new = NewAccount {
        name,
        username,
        email: &email,
        password: &password,
        role: "user",
        faculty: Some(faculty),
        campus: Some(campus),
        gender: Some(&gender),
        birthday,
        bio,
        avatar: &stored[0],
        banner: &stored[1],
        onboarded: false,
    };
    let added = async {
        let mut change = app.write.begin().await?;
        let user = add_account(&mut change, &new).await?;
        code::used_up(&mut change, &email, Kind::Register).await?;
        change.commit().await?;
        Result::Ok(user)
    };
    let user = match added.await {
        Ok(user) => user,
        Err(error) => {
            stored.retain(|name| !name.is_empty());
            app.files.drop(&stored).await;
            return Err(error);
        }
    };
    // The account exists from here on. Without a session the person logs in by hand.
    let (jar, token) = match open_session(&app, jar.clone(), user).await {
        Ok((jar, token)) => (jar, Some(token)),
        Err(_) => (jar, None),
    };
    Ok((StatusCode::CREATED, jar, Json(json!({ "access_token": token }))))
}
