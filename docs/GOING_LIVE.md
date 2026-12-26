# Going live

Everything the live site needs, in order. Values with a secret are typed on the server, never in this repository: it is public, and so are its old commits.

## 1. Server settings (`backend/.env.docker` on the server)

| Setting | Live value |
|---|---|
| `APP_ENV` | `production`. When it is empty the server runs in development, with the test key for payments |
| `DB_*` | A new, empty database, Postgres 19. One from the old version is refused at the start |
| `DB_PASSWORD` | New, and the same value as `POSTGRES_PASSWORD` when Postgres runs in Docker (see below) |
| `DB_MAX_CONNS` | Connections of one server, 40 when empty. All servers together stay below the limit of Postgres, which is 100 when nobody changed it |
| `JWT_SECRET`, `OTP_HMAC_SECRET` | New and random, 32 characters at least: `openssl rand -base64 48` |
| `CHAT_MASTER_KEY` | New: `openssl rand -base64 32`. Keep a copy in a safe place. Without it no message can ever be read again |
| `ADMIN_EMAIL`, `ADMIN_PASSWORD`, `ADMIN_NAME`, `ADMIN_USERNAME` | The first admin, made at the first start. Use a password that was never used before: an old one is in the public commits |
| `SEED_DEV` | `false`, or leave it out. `true` fills the site with demo people |
| `CORS_ALLOW_ORIGINS` | The address of the site, for example `https://sunibgram.com`. Not `*` |
| `TRUSTED_PROXIES` | The addresses of the load balancer or web server in front. For a web server on the same machine: `172.16.0.0/12`, because Docker gives its requests an address of its own network. That is safe as long as `APP_ADDRESS` is `127.0.0.1`. Without this setting everybody shares one address, and one person who types a wrong password can slow down the rest |
| `SMTP_*` | The email account that sends the codes. A Google Workspace account stops at 2000 emails a day, and every sign-up needs one. For the launch, use a company that sends email for apps, with SPF and DKIM set for your domain |
| `SMTP_FROM` | The address that emails come from, when `SMTP_USERNAME` is not one. Most companies that send email for apps give you a user name that is no address |
| `CODES_PER_DAY` | How many codes go out in a day at most, 1800 when empty. Emails about a new login stop at a tenth of it. Keep it a little under the limit of the email account |
| `REDIS_ADDR`, `REDIS_PASSWORD` | Redis 8, started with the same command as in `docker-compose.yml`. The rule for a full Redis must be `volatile-lru`: `volatile-ttl` can bring old copies back. It must not be open to the internet. With `docker-compose.yml`, write the same `REDIS_PASSWORD` in the file `.env` next to it, or leave both empty |
| `COS_*` | See step 3 |
| `KLIPY_API_KEY` | Optional, for GIFs: a key from the KLIPY partner page. A test key stops at 100 calls an hour, so ask KLIPY for a production key before the launch |
| `PAYMENT_*` | Optional, no feature uses them yet. `PAYMENT_API_URL` is `https://payments.biwarasolution.com`. `PAYMENT_LIVE_API_KEY` and `PAYMENT_WEBHOOK_SECRET` come from the page Apps there, which shows each only once |

Leave `COS_ENDPOINT` and `SMTP_TLS` out. They are only for the storage and the mailbox on your own computer.

`docker-compose.yml` itself reads a file `.env` next to it: `POSTGRES_PASSWORD`, `POSTGRES_SHARED_BUFFERS` (a quarter of the memory of the server, for example `2GB` of 8 GB), `APP_ADDRESS` (`0.0.0.0` when the load balancer is another machine, and then only the load balancer may reach port 8080), `REDIS_PASSWORD`, and `APP_IMAGE` and `APP_VERSION` (the name of the release, see step 2).

## 2. Start it

Build each release on your own computer or on GitHub, not on the live server: building takes all of its processor for minutes. Give it a version and send it to an image registry, for example the one of Tencent:

```bash
export APP_IMAGE=<registry>/<name>/sunibgram APP_VERSION=2027-01-10
docker compose -f docker-compose.yml build app
docker compose -f docker-compose.yml push app
```

On the server, with the same `APP_IMAGE` and `APP_VERSION` in `.env`:

```bash
docker compose -f docker-compose.yml pull app
docker compose -f docker-compose.yml up --no-build -d
```

Name the file. Without it Docker also reads `docker-compose.override.yml`, which is for development: it sends no real email and fills the site with demo people.

The image has the server and the website together, so there is one program and one port, 8080. The database gets its tables at the first start.

**The web server in front** (Nginx, or the load balancer of Tencent) sends everything to port 8080. For `/ws` it passes on the `Upgrade` and `Connection` headers and waits at least 90 seconds without data before it closes. It must allow uploads of 25 MB and set `X-Forwarded-For`. Turn on HTTP/2 to the browser: the first visit loads many small files, which wait for each other without it. `/health` is the address for its check.

**Update:** copy the database, change `APP_VERSION`, then `pull` and `up` as above. The site is away for some seconds with one server.

**Go back:** write the version before in `APP_VERSION` and do the same. The database stays as it is, because a new version only adds tables and columns, and the version before does not look at them. What nobody uses any more is removed one release later. See [database.md](database.md).

**More than one server:** `docker-compose.yml` is for one machine, with Postgres and Redis on it. Before the second one, move both to a machine or a service of their own that all servers reach over the private network, never over the internet. Then start only the app on each server, with the same settings and the new `DB_HOST` and `REDIS_ADDR`:

```bash
docker compose -f docker-compose.yml up --no-build --no-deps -d app
```

`DB_MAX_CONNS` of all servers together stays below the limit of Postgres, `APP_ADDRESS` is `0.0.0.0`, and only the load balancer may reach port 8080. See [system_design.md](system_design.md).

Nothing is deployed by itself. The old way to Amazon is gone from GitHub.

## 3. Photos and files on Tencent Cloud (COS)

Do this in the Tencent Cloud console, region Jakarta (`ap-jakarta`).

1. **Two buckets.** Both private: private read, private write. One for photos, which people read only through the CDN of point 3. With public read, the address of the bucket itself stays open, and there is no limit on what that costs. The other for messages and event documents, which only the server gives links to. Tencent adds your account number to the name: `<name>-<APPID>`.
2. **A key that can only do this.** Make a sub-account with programming access only, no console. Allow `name/cos:PutObject`, `name/cos:GetObject` and `name/cos:DeleteObject`, for these two buckets only: `qcs::cos:ap-jakarta:uid/<APPID>:<bucket>/*`.
3. **Your own domain for the photo bucket**, for example `media.sunibgram.com`, with a certificate. On its default address Tencent downloads a photo in place of showing it, for buckets made after 1 January 2024.
   Put the CDN of Tencent in front of the bucket, on this same domain. Without it every photo and video leaves from the bucket, which costs more and is slower. In the CDN: let it sign its own requests to the private bucket (origin authentication), only allow the referer of your site and an empty one, and set a traffic limit for a day that stops the domain, so a copied link cannot run up the bill.
4. **CORS rule on the photo bucket.** Origin: the address of the site. Methods: GET, HEAD. Allowed headers: `*`. Exposed headers: `ETag`, `Content-Length`, `Content-Type`. Max age: 3600. Return `Vary: Origin`: on. "Post again" and "Download photo" need it. Add the same rule to the private bucket for photos in messages.
5. **Settings of the backend:**

```env
COS_REGION=ap-jakarta
COS_BUCKET_MEDIA=<name>-<APPID>
COS_BUCKET_PRIVATE=<name>-<APPID>
COS_CDN_BASE_URL=https://media.sunibgram.com
COS_SECRET_ID=<SecretId of the sub-account>
COS_SECRET_KEY=<SecretKey of the sub-account>
```

The server does not start when one of these is missing.

Set an alarm for the money too, in the billing console of Tencent: one for the whole account and one for traffic of the buckets and the CDN. Nothing in the app tells you that a bill grows.

6. **Try it:** change your photo, send a photo in a message, download it, and delete it again.

## 4. Before the first student

- Old keys of OpenAI, DeepSeek and Midtrans are cancelled at those companies.
- The site is registered with Komdigi as an electronic system operator (PSE).
- Somebody with legal knowledge has read the Terms and the Privacy page.
- `/health` answers `200`, an email code arrives, and the email about a new login shows your real address, not the one of the load balancer. If it does not, `TRUSTED_PROXIES` is wrong and all students share one limit.
- Two browsers with two accounts: a message appears in the other one without a reload. If it does not, `/ws` does not reach the backend.
- The changelog has the real version and date of the launch: `versions.ts` and `news.ts` in `frontend/src/lib/features/about/texts/en` and `texts/id`.
- Google Search Console knows the site and has read `https://sunibgram.com/sitemap.xml`.
- `Checks` on GitHub are green, and Dependabot alerts are on (Settings, Advanced Security). The weekly check runs only for the default branch, so that branch must have the newest version of `.github/workflows/checks.yml`.
- The database is copied every day, and you have restored one copy to see that it works: `pg_restore` into an empty database, start a server on it with the same `CHAT_MASTER_KEY`, log in, open an old message and a photo.
- The buckets keep old versions of files for up to 30 days. The database copy does not hold photos.
- A service outside the server opens `/health` every minute and writes to you when it does not answer `200`, or when the answer has the word `down`, `late` or `many`: then the site still opens, but Redis, a job or the email does not work, or more than 1 of 100 requests failed in the last five minutes (counted from 100 requests on). The log says which.
- Old copies are deleted within 30 days, or deleted accounts live on in them. Say in the Privacy page how long you keep copies.
- The Privacy page names the company that runs the server, under "Where your data is". It also says that emails go through Google. Change that when you use another company.

## 5. What the Privacy page promises, and you do by hand

The privacy law (UU 27/2022) gives you 3 x 24 hours for most of these, counted from the request. Answer only emails from the BINUS address of the account.

| Somebody asks | You do |
|---|---|
| A copy of their data | `docker compose -f docker-compose.yml exec -T app sunibgram export <email> > copy.json`. It leaves out the password, whom their reports are about, and the messages that others wrote. The links to files in it work for a short time, so add the files. Read it before you send it: a group name or a mention can name others |
| To correct their faculty, or to remove their birthday or gender | Change `users.faculty_id` or `user_profiles` in the database, then press Clear copies in Admin, or the old one shows for 5 minutes |
| To delete at once, without the 30 days | They delete the account in Settings first. Then `UPDATE users SET delete_after = now() WHERE email = '...' AND delete_after IS NOT NULL;` The job does the rest within an hour |
| (Terms) You close the account of somebody who breaks the rules | Admin, Users, the account, Close account. They are logged out, get the reason by email, and cannot log in or register again. After an appeal: Open account again. They can still ask you to delete everything: the line above, and then the email can make a new account |
| A parent to delete the account of a child | Check who is asking, then the same |

**When data leaks:** within 3 x 24 hours write to the people it is about and to the authority for personal data. Say which data, when and how it happened, and what you did.

**When the Terms or the Privacy page change:** write to every account before the change counts, and change the date on the page.
