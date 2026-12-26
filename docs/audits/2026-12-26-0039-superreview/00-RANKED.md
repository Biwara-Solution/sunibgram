# Ranked findings — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

| ID | Finding | Severity | Effort | Kind | Pass | Now |
|---|---|---|---|---|---|---|
| [F-01](07-frontend.md) | A failed next page or refetch replaces the open post or chat and destroys typed text | high | S | defect | 1 | fixed |
| [I-01](06-infrastructure.md) | The app container sets no open-file limit, and each live connection needs one | high | S | debt | 1 | fixed |
| [O-01](11-operability.md) | /health says email is up while every code email fails | high | S | defect | 1 | fixed |
| [Y-01](16-system-design.md) | Nothing limits how many uploads wait in memory, and register reads 25 MB without sign-in | high | S | defect | 1 | fixed |
| [A-01](03-structure.md) | Any student can change their own faculty through the API | medium | S | defect | 1 | fixed |
| [A-02](03-structure.md) | Four message files of 20 MB pass the app and are refused above 25 MB | medium | S | defect | 1 | fixed |
| [B-01](14-dependencies.md) | The check of SQL against real tables never runs | medium | S | debt | 1 | fixed |
| [B-02](14-dependencies.md) | The weekly check is not on the default branch | medium | S | defect | 1 | fixed |
| [C-01](05-caching.md) | A second Postgres for reading would bring old copies back, the page says it is ready | medium | S | debt | 1 | fixed |
| [E-01](09-events.md) | A message that arrives during the first load never appears | medium | S | defect | 1 | fixed |
| [E-02](09-events.md) | The app cannot notice a dead live connection | medium | S | defect | 1 | fixed |
| [E-03](09-events.md) | The email about a deleted or closed account is lost when Redis is away | medium | S | defect | 1 | fixed |
| [F-02](07-frontend.md) | Reacting, editing or deleting cancels a refetch that nothing repeats | medium | S | defect | 1 | fixed |
| [F-03](07-frontend.md) | Without a network lists say there is nothing | medium | S | defect | 1 | fixed |
| [F-04](07-frontend.md) | The chat list asks for a failed page again without a stop | medium | S | defect | 1 | fixed |
| [F-05](07-frontend.md) | A poll can go out without photos still being prepared | medium | S | defect | 1 | fixed |
| [F-06](07-frontend.md) | The photo viewer draws a video as a broken picture | medium | S | defect | 1 | fixed |
| [F-07](07-frontend.md) | Focus is lost when a voice note starts and ends | medium | S | defect | 1 | fixed |
| [G-01](12-tests.md) | The race test never sends an unlike or unsave | medium | S | defect | 1 | fixed |
| [G-02](12-tests.md) | The deletion test passes when a counter is forgotten | medium | S | debt | 1 | fixed |
| [G-03](12-tests.md) | Nothing checks ON DELETE and the index of a link | medium | S | debt | 1 | fixed |
| [G-05](12-tests.md) | Removing the place from a photo has no test | medium | S | debt | 1 | fixed |
| [I-02](06-infrastructure.md) | After a new migration the previous version refuses to start | medium | S | debt | 1 | fixed |
| [I-04](06-infrastructure.md) | The second server does not work with the shipped compose file | medium | S | debt | 1 | fixed |
| [I-05](06-infrastructure.md) | The sender must be the SMTP user name | medium | S | defect | 1 | fixed |
| [I-06](06-infrastructure.md) | TRUSTED_PROXIES as written does not fit a web server on the same machine | medium | S | drift | 1 | fixed |
| [I-09](06-infrastructure.md) | A release built as the guide says has no GIFs | medium | S | drift | 2 | fixed |
| [K-01](13-records.md) | The test command points at the Redis of the development app | medium | S | defect | 1 | fixed |
| [K-02](13-records.md) | Privacy is wrong about how long an IP is kept | medium | S | drift | 1 | fixed |
| [K-03](13-records.md) | Privacy leaves out crash reports and reports you wrote | medium | S | drift | 1 | fixed |
| [K-04](13-records.md) | Privacy says the profile of a private account is hidden | medium | S | drift | 1 | fixed |
| [K-05](13-records.md) | counts.sql skips four counters | medium | S | drift | 1 | fixed |
| [M-01](18-cost.md) | Writing the form type in capitals skips the daily upload quota | medium | S | defect | 1 | fixed |
| [M-03](18-cost.md) | Sign-in alerts do not count toward the daily mail limit | medium | S | debt | 1 | fixed |
| [M-04](18-cost.md) | A file whose clean-up fails stays in storage for good | medium | S | defect | 1 | fixed |
| [O-02](11-operability.md) | Nothing tells the owner when the app answers with errors | medium | S | debt | 1 | fixed |
| [O-03](11-operability.md) | Files of deleted accounts can stay for ever and the job counts as done | medium | S | defect | 1 | fixed |
| [O-06](11-operability.md) | The copy of someone's data leaves out nine tables | medium | S | defect | 2 | fixed |
| [P-01](01-performance.md) | My faculty lacks the two query fixes of its neighbours | medium | S | debt | 1 | disproved |
| [R-01](08-reliability.md) | An error after the commit makes send again send a message twice | medium | S | defect | 1 | fixed |
| [R-03](08-reliability.md) | Blocking is separate steps, and a follow can survive a block | medium | S | defect | 1 | fixed |
| [R-04](08-reliability.md) | Removing a reported post is two transactions | medium | S | defect | 1 | fixed |
| [R-05](08-reliability.md) | Renewing the session has no time limit | medium | S | defect | 1 | fixed |
| [R-07](08-reliability.md) | A like and an unlike at the same moment lock each other and one gets an error | medium | S | defect | 1 | fixed |
| [S-01](02-scalability.md) | One person can hold any number of live connections, each with its own typing allowance | medium | S | debt | 1 | fixed |
| [S-02](02-scalability.md) | One person can put any number of different reactions on a message | medium | S | debt | 1 | fixed |
| [T-01](10-access.md) | The hidden-post answer tells outsiders who posts in a private community | medium | S | defect | 1 | fixed |
| [T-02](10-access.md) | A banned or removed member can put new text into the community by editing | medium | S | defect | 1 | fixed |
| [W-01](15-client-delivery.md) | A missing hashed file is answered 404 with keep for a year | medium | S | defect | 1 | fixed |
| [W-02](15-client-delivery.md) | A public page opened with a slash at the end has no styles and no script | medium | S | defect | 1 | fixed |
| [W-03](15-client-delivery.md) | Windows that load on demand do nothing in a tab older than the last deploy | medium | S | defect | 1 | fixed |
| [Y-02](16-system-design.md) | A busy Postgres makes every server report itself dead | medium | S | debt | 1 | disproved |
| [Y-04](16-system-design.md) | A few stalled uploads of one person refuse the uploads of everyone | medium | S | defect | 2 | fixed |
| [Y-05](16-system-design.md) | The memory for forms does not count the second copy of a video | medium | S | defect | 2 | fixed |
| [G-04](12-tests.md) | The live chat logic has no unit test | medium | M | debt | 1 | fixed |
| [I-03](06-infrastructure.md) | A release is built on the live server and leaves no named image | medium | M | debt | 1 | fixed |
| [M-02](18-cost.md) | The traffic limit covers only the CDN, both buckets also answer directly | medium | M | debt | 1 | fixed |
| [O-04](11-operability.md) | What an admin did is only in a rotating log | medium | M | debt | 1 | fixed |
| [O-05](11-operability.md) | The promised copy of data cannot be made without writing code | medium | M | debt | 1 | fixed |
| [R-02](08-reliability.md) | Six creating routes are not behind once | medium | M | drift | 1 | fixed |
| [S-03](02-scalability.md) | Going public accepts waiting requests one transaction at a time | medium | M | debt | 1 | fixed |
| [W-04](15-client-delivery.md) | The first load of the app is 87 files in two waves | medium | M | debt | 1 | fixed |
| [A-03](03-structure.md) | Four server limits have no words, so the app says try again | low | S | defect | 1 | fixed |
| [A-05](03-structure.md) | The time parser of events is written twice | low | S | debt | 1 | fixed |
| [B-04](14-dependencies.md) | No formatter for the website and no record of it | low | S | debt | 1 | fixed |
| [B-05](14-dependencies.md) | ESLint is configured through a deprecated function | low | S | debt | 1 | fixed |
| [C-02](05-caching.md) | People you may know can offer a followed person again | low | S | defect | 1 | fixed |
| [C-03](05-caching.md) | Community changes drop search pages that hold nothing about communities | low | S | debt | 1 | fixed |
| [C-04](05-caching.md) | Clear copies deletes values that exist only in Redis | low | S | defect | 1 | fixed |
| [C-05](05-caching.md) | After a crash Redis can bring forgotten copies back | low | S | debt | 1 | fixed |
| [D-01](04-database.md) | Membership is asked before the upload and not again at the save | low | S | defect | 1 | fixed |
| [E-04](09-events.md) | A follow request can exist that its receiver never sees | low | S | defect | 1 | fixed |
| [E-05](09-events.md) | Email workers spin when Redis answers with an error | low | S | defect | 1 | fixed |
| [E-06](09-events.md) | Eleven open tabs close each other for ever | low | S | defect | 2 | fixed |
| [F-08](07-frontend.md) | An avi file is accepted and shown broken | low | S | defect | 1 | fixed |
| [F-09](07-frontend.md) | The border of search fields is almost invisible | low | S | defect | 1 | fixed |
| [F-10](07-frontend.md) | Three pin hooks read the value the change flips | low | S | debt | 1 | fixed |
| [F-11](07-frontend.md) | Weights and corners outside DESIGN.md | low | S | drift | 1 | fixed |
| [F-12](07-frontend.md) | A short answer of the server breaks the list of comments | low | S | defect | 2 | fixed |
| [F-13](07-frontend.md) | A sent message can be missing while the chat still loads | low | S | defect | 2 | fixed |
| [F-14](07-frontend.md) | Sending again with another setting can return the first post | low | S | defect | 2 | fixed |
| [G-06](12-tests.md) | Deleting a group and refusals have no test | low | S | debt | 1 | fixed |
| [G-07](12-tests.md) | CLAUDE.md promises a folder check that the backend does not have | low | S | drift | 1 | fixed |
| [G-08](12-tests.md) | Two tables with the same counter name hide each other in the check | low | S | debt | 2 | fixed |
| [G-09](12-tests.md) | The race test never unfollows | low | S | debt | 2 | fixed |
| [G-10](12-tests.md) | The GIF test looks for an admin, whom search never shows, and passes only by speed | low | S | defect | 3 | fixed |
| [I-07](06-infrastructure.md) | Mistyped DB_SSLMODE, HOST and secrets are accepted silently | low | S | defect | 1 | fixed |
| [I-08](06-infrastructure.md) | PORT and REDIS_PASSWORD break the compose setup | low | S | drift | 1 | fixed |
| [K-06](13-records.md) | Two absolute rules that the schema breaks | low | S | drift | 1 | fixed |
| [K-07](13-records.md) | The load rule leaves out that requests with a body do not count | low | S | drift | 1 | fixed |
| [K-08](13-records.md) | Privacy says KLIPY is only in messages | low | S | drift | 1 | fixed |
| [K-09](13-records.md) | Pointers for photo sizes name the wrong file | low | S | drift | 1 | fixed |
| [K-10](13-records.md) | Committed Claude settings are of another machine | low | S | debt | 1 | fixed |
| [K-11](13-records.md) | Closing and deleting an account need Redis, and no page says so | low | S | drift | 2 | fixed |
| [M-05](18-cost.md) | Nothing tells the owner that storage or traffic grows | low | S | debt | 1 | fixed |
| [P-02](01-performance.md) | A search for one or two letters can read every post | low | S | debt | 1 | disproved |
| [P-03](01-performance.md) | The list of own feeds reads the whole table | low | S | debt | 1 | fixed |
| [R-06](08-reliability.md) | Saved changes answer with an error when the clean-up fails | low | S | defect | 1 | fixed |
| [R-08](08-reliability.md) | Removing a reported post while its author deletes it can lock both | low | S | defect | 2 | fixed |
| [S-04](02-scalability.md) | Each live event walks through all connected people | low | S | debt | 1 | fixed |
| [S-05](02-scalability.md) | Reactions at the same moment pass the limit of six | low | S | defect | 2 | fixed |
| [T-03](10-access.md) | A blocked person can page through followers of the blocker | low | S | defect | 1 | fixed |
| [W-05](15-client-delivery.md) | The font is asked for late and moves the text | low | S | debt | 1 | fixed |
| [W-06](15-client-delivery.md) | Every page waits for the styles of the public pages | low | S | debt | 1 | fixed |
| [W-07](15-client-delivery.md) | People you may know pushes the events down | low | S | defect | 1 | fixed |
| [Y-03](16-system-design.md) | No record says whether a second university shares the feed | low | S | debt | 1 | tracked |
| [A-04](03-structure.md) | Server code that no client uses | low | M | debt | 1 | fixed |
| [B-03](14-dependencies.md) | Every push builds everything, also for text only | low | M | debt | 1 | fixed |
