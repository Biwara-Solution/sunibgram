# How the system works

For people who run or change Sunibgram. It says what the parts do, what happens when one of them breaks, how many students it carries, and what to add first when that is not enough. The database has [a page of its own](database.md), and so has [the feed](feed_algorithm.md).

## Parts

```
browser ── CDN / load balancer ──┬── server (Rust): website files, /api, /ws ──┬── Postgres   everything that must not be lost
                                 └── more of the same server                   ├── Redis      copies, limits, live events, emails that wait
                                                                               ├── Tencent COS   photos, videos, documents
photos and videos come from the CDN in front of the photo bucket               └── email service
```

- **One program.** The server gives out the built website, answers the API and holds the live connections. There is no Node server. A server keeps nothing of its own that matters, so more of them can run side by side.
- **`/` is two pages.** Without the cookie `sid` it is the public front page, with it the app. The answer says `Vary: Cookie`, so a copy in between must not mix them up.
- **Postgres is the only truth.** Everything else can be lost and is made again from it, except emails that wait and limits that are being counted.
- **Work that can wait goes after the answer**: notices, emails, live events. Jobs (scores of the feed, counting views, deleting what ended) run on one server at a time, two at once at most.

## Copies in Redis

A copy may never be wrong by accident. This is how:

1. A reader that finds no copy first takes a ticket, then asks the database. It may only keep its copy when nothing changed since the ticket.
2. A change deletes the copy and leaves a mark for 60 seconds, which makes the open tickets worthless.
3. When Redis does not hear "forget this", the server remembers it, does not read these copies, and tells Redis when it is back.
4. A list has the versions of what it depends on in its name. After a change nobody finds the old list any more.
5. One post is one copy (`post:<id>`). Lists only hold numbers of posts, so a change to a post is a change in one place.

**Who may see something is never answered from a copy.** It is asked from the database each time.

Old on purpose: the order of For you stays the same for one visit, the parts of it that everyone shares are up to 15 seconds old, and Top lists up to a minute. Most copies end after 5 minutes, lists of people after 10. That is also the longest that something can be old when Redis cannot be reached and the server crashes at the same moment.

The app works without Redis, only slower. Two things then wait, because their email must not be lost: closing an account and deleting one.

Redis has a fixed size and drops what was not used for the longest time (`volatile-lru`). Do not use `volatile-ttl`: it would drop the marks first.

## When there is too much to do

- A server works on 512 requests at a time. The next one gets `503 try_again` with `Retry-After` at once, which costs almost nothing. `/health`, open live connections and requests with a body (new posts, uploads) do not count. Forms over 1 MB may take 250 MB of memory together, at most 3 at a time for one person, and 60 MB more for people who are not signed in.
- A request waits 3 seconds at most for a database connection, and a query runs 10 seconds at most.
- The website waits a random, growing time before it asks again, and follows `Retry-After`. Otherwise everyone would come back at the same moment.
- One person can make 240 changes a minute. Sign-in, codes and uploads have limits of their own.
- Reading and changing use different connections, so slow lists never stop a new post.

## When something breaks

All of these were tried with 1,000 students online. Afterwards every counter and every copy was compared with the database. Nothing was wrong and nothing was lost.

| What broke | What people saw |
|---|---|
| Redis off for 15 seconds | Slower for moments, 2 seconds at worst. Nothing refused |
| Postgres restarted | About one second of "try again", 0.6% of the requests in that minute |
| One of two servers stopped | Requests that had begun were finished. Live connections open again on the other server |
| File storage and mailbox off | Nothing. Emails and deletions wait and are done later |

## How much it carries

Measured with `backend/loadtest` on 10,000 students and 200,000 posts. A student does something every 2 to 8 seconds. The app, Postgres, Redis and the program that acts as students shared one laptop, so a real server gives other numbers. The times are what 95 of 100 answers stay under.

| Students at once | Servers | For you (limit 200 ms) | Reading (500 ms) | Writing (800 ms) | Refused (1%) |
|---|---|---|---|---|---|
| 300 | 1 | 38 ms | 14 ms | 8 ms | 0% |
| 1,000 | 1 | 41 ms | 10 ms | 8 ms | 0% |
| 1,000, who all open the app at the same moment | 1 | 39 ms | 10 ms | 8 ms | 0% |
| 1,000 for 30 minutes, while the laptop also built the app | 1 | 92 ms | 40 ms | 66 ms | 0% |
| 2,000 | 1 | 41 ms | 12 ms | 9 ms | 0% |
| 3,000 | 1 | 54 ms | 18 ms | 28 ms | 0% |
| **4,000** | 1 | **177 ms** | 100 ms | 85 ms | 0% |
| 5,000 | 1 | 835 ms, missed | 226 ms | 184 ms | 0.27% |
| 5,000 | 2 | 281 ms, missed | 165 ms | 109 ms | 0% |

- **The limit is about 4,000 students** on such a computer. Before that, nothing is refused and no live connection drops.
- **Far too many:** with 8,000 at once an earlier build refused 48% and dropped 57 live connections. It did not crash, and answered normally as soon as they were gone.
- **Memory:** 140 MB for one server with 3,000 students. In the 30 minutes it stayed at 86 MB after the first minutes.
- **One very busy post:** 2,000 students who all like and answer the same post refuse at most 0.6%.
- **Something breaks with 1,000 students online:** without Redis for 15 seconds nothing is refused and the slowest answer takes 2 seconds. A restart of Postgres refuses 0.6%. Without the file storage and the mailbox nobody notices.
- After every run all counts matched, and no copy in Redis differed from the database.

## What to add first

1. **More servers behind the load balancer.** Two were tried: a message from one reaches the other in about 12 ms, and a change on one shows on the other at once. Keep `DB_MAX_CONNS` of all servers together under the limit of Postgres.
2. **A larger Postgres.** It is what gets full first. For you is about half of its work.
3. **The CDN for the website files too**, not only for photos.
4. **A second Postgres for reading.** The code already separates reading and changing (`app.read`, `app.write`), but it is not ready: a second Postgres is always a moment behind. Reads that fill a copy in Redis, check a session or decide who may see something must first move to `app.write`, or a change would come back as an old copy.

Not decided: whether a second university shares the feed, or has one of its own. Today everybody sees everybody. Decide it before the second one gets in, because every list of posts and people would need the university in it.

Not built, because one university does not need it: a database split over many machines, a message queue such as Kafka, and writing every new post into the feed of every follower.

## Why the feed is made when it is opened

| Platform | What they do | Here |
|---|---|---|
| X, Bluesky | Write each new post into the list of every follower. People with very many followers are a problem | The feed is put together when somebody opens it, from at most 1,000 follows with 20 posts each. It does not matter how many followers an author has |
| Facebook | Tickets, so an old copy can never come back | The same idea, points 1 to 3 above |
| Threads | Work that can wait goes to a queue with a speed limit | Notices, emails and jobs, a few at a time |
| Discord | The same question from many people goes to the database once | Lists that everyone shares are read once |
| Amazon | Refuse early when full, short waits, random pauses | "When there is too much to do" above |

Sources: [Threads](https://engineering.fb.com/2023/12/19/core-infra/how-meta-built-the-infrastructure-for-threads/), [Meta: cache](https://engineering.fb.com/2022/06/08/core-infra/cache-made-consistent/), [Facebook: memcache](https://www.micahlerner.com/2021/05/31/scaling-memcache-at-facebook.html), [Discord](https://discord.com/blog/how-discord-stores-trillions-of-messages), [Bluesky](https://jazco.dev/2025/02/19/imperfection/), [X in 2013](http://highscalability.com/blog/2013/7/8/the-architecture-twitter-uses-to-deal-with-150m-active-users.html), [Amazon: overload](https://aws.amazon.com/builders-library/using-load-shedding-to-avoid-overload/), [Amazon: trying again](https://aws.amazon.com/builders-library/timeouts-retries-and-backoff-with-jitter/).
