# Ranked findings — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

| ID | Finding | Severity | Effort | Kind | Domain | Status |
|---|---|---|---|---|---|---|
| B-01 | One signed-in request can exhaust server memory through Fiber 2.52.6's form decoder | critical | S | defect | dependencies | new |
| B-02 | A small crafted WebP passes the 25-million-pixel limit and decodes to about 1 GiB | critical | S | defect | dependencies | new |
| T-01 | Opening a reply shows the hidden post it answers | critical | S | defect | access | new |
| T-02 | Every student profile can be read without signing in, which also defeats a block | critical | S | defect | access | new |
| D-01 | An unsent message keeps its content in the database and its files in storage | high | S | defect | database | new |
| F-01 | Saved and Liked cannot be reached between 640 and 999 px | high | S | defect | frontend | new |
| F-02 | A post, reply or message can go out without the photo that is still being prepared | high | S | defect | frontend | new |
| G-01 | The rule for who may reply exists twice, and only the display copy is tested | high | S | debt | tests and guards | new |
| G-02 | No automation runs any check, and the main documented test command passes while skipping the database tests | high | S | debt | tests and guards | new |
| I-01 | No service in `docker-compose.yml` has a restart policy or resource limits | high | S | debt | infrastructure | new |
| M-01 | Nothing limits how much email a caller can make the server send | high | S | debt | cost | new |
| O-01 | Nobody is told when the site, a job or email stops | high | S | debt | operability | new |
| R-01 | Deleting a post leaves its poll pictures, and often its photos, on the public address | high | S | defect | reliability | new |
| R-02 | A failed avatar or banner upload destroys the old picture and leaves the profile pointing at it | high | S | defect | reliability | new |
| R-03 | Profile saves write every column from an old copy, so edits undo each other and a failed read wipes the profile | high | S | defect | reliability | new |
| S-01 | Timed jobs can lock up a server's whole write pool when `DB_MAX_CONNS` is 20 or less | high | S | defect | scalability | new |
| S-02 | One community event can invite every student, and any invited person can notify them all again | high | S | debt | scalability | new |
| S-03 | One message in a busy group causes up to 10,000 live events, almost all without news | high | S | debt | scalability | new |
| T-03 | A blocked or removed person can still send text into a chat by editing an old message | high | S | defect | access | new |
| T-04 | Another website can sign a visitor into the attacker's account | high | S | defect | access | new |
| T-05 | Uploaded files keep the type that the sender wrote | high | S | defect | access | new |
| W-01 | The emoji picker ships in the first load of every page | high | S | defect | client delivery | new |
| D-02 | Usernames are unique by exact case, but mentions look them up in lowercase | high | M | defect | database | new |
| G-03 | Chat and group rules in the use cases have no test | high | M | debt | tests and guards | new |
| G-04 | Sign-up, code sending, refresh and logout have no test of the working path | high | M | debt | tests and guards | new |
| G-05 | Admin checks and event states in the community and event services have no test | high | M | debt | tests and guards | new |
| G-06 | The frontend has no tests, including the code that keeps people signed in | high | M | debt | tests and guards | new |
| M-02 | One account can upload gigabytes a minute, with no storage quota | high | M | debt | cost | new |
| O-02 | One SMTP refusal throws away every email, with no way to resend | high | M | defect | operability | new |
| P-01 | Following and My communities check post visibility on up to 21 posts per owner to return 20 posts | high | M | debt | performance | new |
| R-04 | Creating a post is several separate writes, so a failure leaves a live post without its photos or poll | high | M | defect | reliability | new |
| R-05 | A deploy cancels the requests it promises to finish | high | M | defect | reliability | new |
| Y-01 | Sign-in sessions exist only in the cache, so a password reset can succeed without signing anyone out | high | M | defect | system design | new |
| Y-02 | Every sign-up depends on one mailbox, shared with optional sign-in alerts | high | M | debt | system design | new |
| B-03 | The backend is pinned to Go 1.24, which no longer gets security fixes | medium | S | debt | dependencies | new |
| B-04 | Nothing checks dependencies for known vulnerabilities | medium | S | debt | dependencies | new |
| B-05 | The frontend runs on Node 20 in Docker and Node 24 locally, and nothing pins either | medium | S | debt | dependencies | new |
| C-01 | The username history of a deleted account stays public from the cache for up to 30 days | medium | S | defect | caching | new |
| C-02 | A failed database read is cached as "does not follow" for five minutes | medium | S | defect | caching | new |
| C-03 | Group chat changes report failure after they were saved when Redis is down | medium | S | defect | caching | new |
| C-04 | Correcting a faculty by hand, as the going-live guide says, shows the old one for a day | medium | S | debt | caching | new |
| C-05 | The live Redis settings are not in the going-live guide | medium | S | debt | caching | new |
| D-03 | Two quick changes of a poll vote are both counted | medium | S | defect | database | new |
| D-04 | Community names are unique only by a check before the insert | medium | S | defect | database | new |
| D-05 | Editing a community event writes the whole old row back | medium | S | defect | database | new |
| D-06 | Leaving a group chat lowers `member_count` outside the transaction and ignores the error | medium | S | defect | database | new |
| D-07 | Deleting an account also deletes the reports that person sent | medium | S | defect | database | new |
| E-01 | A live connection opened again after a visit to `/admin` or `/about` never loads what it missed | medium | S | defect | events | new |
| E-02 | A shutdown that passes 20 seconds skips the wait for emails being sent | medium | S | defect | events | new |
| F-03 | The composer accepts files up to 25 MB, and the server refuses post files over 5 MB | medium | S | defect | frontend | new |
| F-04 | Edit profile shows the wrong campus the first time it opens | medium | S | defect | frontend | new |
| F-05 | Failed loads are drawn as "nobody", "0" or an endless skeleton | medium | S | defect | frontend | new |
| F-06 | "Is typing" stays on when the other person closes the app | medium | S | defect | frontend | new |
| F-07 | Keyboard focus is lost when the pressed control is replaced | medium | S | defect | frontend | new |
| G-07 | Database tests empty any Redis they are pointed at, and only a comment prevents a wrong target | medium | S | debt | tests and guards | new |
| G-08 | The test for deleted accounts uses hand-written lists, so a new file or count column goes unnoticed | medium | S | debt | tests and guards | new |
| G-09 | One backend test fails now and then | medium | S | defect | tests and guards | new |
| I-02 | The frontend image drops `API_URL` at runtime but bakes it into the `/api` rewrite | medium | S | defect | infrastructure | new |
| I-03 | The backend has no `.dockerignore`, so both secret files enter the builder layer | medium | S | debt | infrastructure | new |
| I-04 | GOING_LIVE.md asks for a root `.env`, which git does not ignore in a public repository | medium | S | debt | infrastructure | new |
| K-01 | The Privacy list of what is kept leaves out data the app stores | medium | S | drift | records and drift | new |
| K-02 | The go-live check "the log shows the real address of a visitor" cannot be done | medium | S | drift | records and drift | new |
| K-03 | `docs/api-coverage-report.md` is a stale worklist with "High" items | medium | S | drift | records and drift | new |
| K-04 | Two About-page specs contradict DESIGN.md and the built page | medium | S | drift | records and drift | new |
| M-03 | Changing a group photo, or deleting the group, never deletes the old photo | medium | S | defect | cost | new |
| M-04 | The going-live guide puts all photo traffic on the bucket, with no CDN and no hotlink rule | medium | S | debt | cost | new |
| O-03 | A panic is answered with its own text and never logged | medium | S | defect | operability | new |
| O-04 | Several settings fail late or silently, and `PORT` is documented nowhere | medium | S | debt | operability | new |
| O-05 | A crash in the frontend is invisible to the operator and takes the whole page | medium | S | debt | operability | new |
| O-06 | The restore is not written down, and the photo buckets have no backup | medium | S | debt | operability | new |
| O-07 | Records of who deleted an event or community can go missing unnoticed | medium | S | debt | operability | new |
| P-02 | Building a page of posts waits for independent reads in series | medium | S | debt | performance | new |
| P-03 | Sending a chat message holds the room lock while it loads display data | medium | S | debt | performance | new |
| P-04 | The For You pool reads every followed person, without a cap | medium | S | debt | performance | new |
| P-05 | The hourly cleanup of seen posts may read most of the table | medium | S | debt | performance | new |
| R-06 | A token refresh that runs during sign-out brings the session back | medium | S | defect | reliability | new |
| R-07 | Saving an event writes back an old status and can undo an admin's decision or a cancellation | medium | S | defect | reliability | new |
| R-08 | Storage calls have no time limit, and one hung call can stop the account deletion job | medium | S | defect | reliability | new |
| R-09 | Two requests that open a new profile at the same time give one of them an error | medium | S | defect | reliability | new |
| S-04 | Each notice makes every open app of the reader run the heavy count query | medium | S | debt | scalability | new |
| S-05 | Emails wait in line without an age, so an outage delays new sign-up codes behind dead ones | medium | S | debt | scalability | new |
| S-06 | Deleting an account keeps popular posts locked while it searches all messages | medium | S | debt | scalability | new |
| S-07 | Notices are kept forever | medium | S | debt | scalability | new |
| S-08 | After a restart, everyone reconnects within a quarter of a second | medium | S | debt | scalability | new |
| T-06 | The live session id is written to the log when Redis fails | medium | S | defect | access | new |
| T-07 | Turning a private community public exposes every old post without a warning | medium | S | defect | access | new |
| T-08 | Someone who leaves or is removed from a private community keeps its events | medium | S | defect | access | new |
| T-09 | The pages of the site send no browser protection headers | medium | S | debt | access | new |
| W-02 | Every post on screen sends extra route requests to the Next server | medium | S | debt | client delivery | new |
| W-03 | The "Show new posts" bar pushes the feed down | medium | S | defect | client delivery | new |
| W-04 | Every loaded message renders again on each typing event | medium | S | debt | client delivery | new |
| W-05 | Uploaded photos have no cache lifetime | medium | S | debt | client delivery | new |
| Y-03 | The going-live guide never says how the public address is split between the two servers | medium | S | debt | system design | new |
| A-01 | Post creation exists twice, and the community copy accepts an empty post | medium | M | defect | structure | new |
| A-02 | Length limits are typed by hand in use cases and disagree with the app | medium | M | debt | structure | new |
| A-03 | `*gorm.DB` is part of domain repository interfaces | medium | M | drift | structure | new |
| A-04 | Session checks and Redis key names are copied across layers | medium | M | debt | structure | new |
| C-06 | A reader can put an old value back right after a write removed it, for up to 24 hours | medium | M | defect | caching | new |
| D-08 | "One faculty per student" and "one pinned post" are not enforced by the schema | medium | M | defect | database | new |
| E-03 | Notices exist only in memory, so a stop or one database error loses them | medium | M | defect | events | new |
| E-04 | A signed-out session can keep its live connection, because access is checked only at connect | medium | M | defect | events | new |
| E-05 | A photo message is visible before its files exist, and arrives below newer messages | medium | M | defect | events | new |
| F-08 | Clearing the birthday says "Profile saved" and changes nothing | medium | M | defect | frontend | new |
| F-09 | A link opened while logged out is lost after login | medium | M | defect | frontend | new |
| F-10 | 52 buttons in 42 files turn `disabled` while they save, against the written rule | medium | M | debt | frontend | new |
| K-05 | Closing an account for breaking the rules does not keep the person out | medium | M | drift | records and drift | new |
| K-06 | `docs/DATABASE_SCHEMA.md` describes a database that no longer exists | medium | M | drift | records and drift | new |
| O-08 | A log line cannot be tied to a request or a person | medium | M | debt | operability | new |
| P-06 | Checks on a list of people run one person at a time | medium | M | debt | performance | new |
| P-07 | Deleting a group deletes its files one by one while the person waits | medium | M | debt | performance | new |
| P-08 | The people widget on the desktop side panel aggregates friends of friends | medium | M | debt | performance | new |
| R-10 | A lost answer makes "send again" create a second message, and one hung request blocks the chat | medium | M | defect | reliability | new |
| S-09 | Search and follow-list tag sets in Redis never shrink while people use the app | medium | M | debt | scalability | new |
| S-10 | Everyone who opens the app updates the same popular post rows | medium | M | debt | scalability | new |
| T-10 | One session id never changes, travels in every token, and outlives a failed sign-out-everywhere | medium | M | defect | access | new |
| T-11 | Videos keep the place where they were filmed | medium | M | defect | access | new |
| W-06 | Public and sign-in pages load the whole signed-in app frame | medium | M | debt | client delivery | new |
| W-07 | The session request waits for all JavaScript | medium | M | debt | client delivery | new |
| W-08 | Opening a post or profile waits for a server render of a client-only page | medium | M | debt | client delivery | new |
| W-09 | Profile, community and own-feed pages load posts only after the header | medium | M | debt | client delivery | new |
| A-05 | WebAPI and Application import concrete Infrastructure | medium | L | drift | structure | new |
| W-10 | PostList never takes a post out of the page | medium | L | debt | client delivery | new |
| Y-04 | The error contract between server and app is English sentences | medium | L | debt | system design | new |
| A-06 | About 20 DTOs, methods and helpers are never used | low | S | debt | structure | new |
| B-06 | Alpine 3.21 is past its support period | low | S | debt | dependencies | new |
| B-07 | Development uses Turbopack and production uses webpack, with no reason recorded | low | S | debt | dependencies | new |
| B-08 | Neither part has an enforced formatter, and committed Go files are already unformatted | low | S | debt | dependencies | new |
| B-09 | A separate Helmet module duplicates the one inside Fiber | low | S | debt | dependencies | new |
| B-10 | The ESLint preset is two patches behind Next.js | low | S | debt | dependencies | new |
| B-11 | Workflow actions that can reach the deploy role are pinned by movable tags | low | S | debt | dependencies | new |
| C-07 | A campus change in the seeder stays invisible for up to 30 days | low | S | defect | caching | new |
| C-08 | Deleting an event or a community clears its cached posts on the wrong side of the delete | low | S | defect | caching | new |
| C-09 | The cache records do not match the keys in the code | low | S | drift | caching | new |
| D-09 | "One open report per person and thing" is a count before the insert | low | S | defect | database | new |
| E-06 | A panic in a timed job or an email worker stops the whole server | low | S | debt | events | new |
| E-07 | A late leaderboard run saves the wrong seven days under last week's date | low | S | defect | events | new |
| F-11 | A failed theme change or chat mute goes back without saying so | low | S | defect | frontend | new |
| F-12 | Saving a profile downloads every scrolled page of every feed again | low | S | debt | frontend | new |
| I-05 | The backend container runs as root | low | S | debt | infrastructure | new |
| I-06 | The frontend runtime uses the full Node image | low | S | debt | infrastructure | new |
| K-07 | The News page says shipped features are still to come | low | S | drift | records and drift | new |
| K-08 | `NEXT_PUBLIC_APP_URL` is documented as a build setting, but the Docker build ignores it | low | S | drift | records and drift | new |
| M-05 | Opening the GIF tab again reloads every page already scrolled | low | S | debt | cost | new |
| M-06 | The weekly leaderboard job saves a row per active student for a page nobody can open | low | S | debt | cost | new |
| P-09 | The list of who liked a post reads all its likes for every page | low | S | debt | performance | new |
| S-11 | The cache of private photo links searches itself under one lock, and each server makes other links | low | S | debt | scalability | new |
| W-11 | No budget would notice a doubled first load | low | S | debt | client delivery | new |
| A-07 | Two cache abstractions exist, and most of the domain one is unused | low | M | debt | structure | new |
| A-08 | The storage interface exists, but 12 use cases and one controller take the concrete struct | low | M | debt | structure | new |
| A-09 | Backend routes have no client | low | M | debt | structure | new |
| M-07 | Nothing finds or expires files that no row points at | low | M | debt | cost | new |
| P-10 | A profile page makes about 11 reads in series | low | M | debt | performance | new |
| W-12 | Chat photos download at full size for a 240 px box | low | M | debt | client delivery | new |
| Y-05 | Reads and writes are split for a replica that cannot be configured | low | M | debt | system design | new |
