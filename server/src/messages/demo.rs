//! The chats of the demo data. They are here and not in `demo.sql`, because messages are encrypted.

use sqlx::PgConnection;

use super::crypto;
use crate::{app::App, core::error::Result};

/// The name of the group, or none for two people, then who is in it and what they said.
type Room = (Option<&'static str>, &'static [&'static str], &'static [(&'static str, &'static str)]);

const ROOMS: &[Room] = &[
    (
        None,
        &["Octa.hi", "devin.hi"],
        &[
            ("devin.hi", "yo are you going to the bootcamp saturday?"),
            ("Octa.hi", "I'm literally running it lol"),
            ("devin.hi", "oh. right. see you there then 😭"),
            ("Octa.hi", "save me a seat in the front"),
        ],
    ),
    (
        Some("BNCC Core Team"),
        &["Octa.hi", "irfan.hi", "hana.hi", "devin.hi"],
        &[
            ("Octa.hi", "ok team, bootcamp prep checklist in the doc"),
            ("hana.hi", "slides are 80% done, will finish tonight"),
            ("irfan.hi", "backend demo repo is ready 👍"),
            ("devin.hi", "I'll handle registration desk"),
            ("Octa.hi", "legends. let's gooo"),
        ],
    ),
    (
        Some("Photo Walk Squad"),
        &["gilang.hi", "dina.hi", "chermiese", "hana.hi"],
        &[
            ("gilang.hi", "meet at anggrek lobby 6pm sharp"),
            ("dina.hi", "bringing my tripod finally"),
            ("chermiese", "can someone lend me a 50mm 🥺"),
            ("hana.hi", "I got you chermiese"),
        ],
    ),
];

pub async fn add(app: &App, change: &mut PgConnection) -> Result<()> {
    for (name, people, said) in ROOMS {
        let (key, stored) = crypto::new_key(&app.config.chat_master_key)?;
        let sealed = said.iter().map(|(_, words)| crypto::seal(&key, words.as_bytes())).collect::<Result<Vec<_>>>()?;
        let people: Vec<String> = people.iter().map(|name| (*name).to_owned()).collect();
        let senders: Vec<String> = said.iter().map(|(who, _)| (*who).to_owned()).collect();
        // Everyone has read everything, so nobody begins with a badge.
        sqlx::query!(
            "WITH person AS (
                SELECT u.user_id, u.user_name, p.n FROM unnest($4::text[]) WITH ORDINALITY AS p (name, n)
                JOIN users u ON u.user_name = p.name
            ), room AS (
                INSERT INTO chat_rooms (type, name, encrypted_key, member_count, pair_key, created_at)
                SELECT CASE WHEN $1::text IS NULL THEN 'private' ELSE 'group' END, $1, $2, count(*),
                    CASE WHEN $1::text IS NULL THEN min(user_id) || ':' || max(user_id) END, now() - interval '1 day'
                FROM person RETURNING room_id
            ), said AS (
                INSERT INTO chats (room_id, sender_id, message, created_at)
                SELECT room.room_id, person.user_id, line.words, now() - interval '3 hours' + line.n * interval '2 minutes'
                FROM room, unnest($3::text[], $5::text[]) WITH ORDINALITY AS line (words, who, n)
                JOIN person ON person.user_name = line.who ORDER BY line.n
                RETURNING chat_id
            )
            INSERT INTO chat_room_members (room_id, user_id, joined_at, last_read_chat_id)
            SELECT room.room_id, person.user_id, now() - interval '1 day' + person.n * interval '1 second',
                (SELECT max(chat_id) FROM said)
            FROM room, person",
            *name,
            stored,
            &sealed,
            &people,
            &senders
        )
        .execute(&mut *change)
        .await?;
    }
    Ok(())
}
