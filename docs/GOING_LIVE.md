# Going live

Everything the live site needs, in order. Values with a secret are typed on the server, never in this repository: it is public, and so are its old commits.

## 1. Server settings (`backend/.env.docker` on the server)

| Setting | Live value |
|---|---|
| `DB_*` | A new, empty database, Postgres 19. One from the old version is refused at the start |
| `DB_PASSWORD` | New, and the same value as `POSTGRES_PASSWORD` when Postgres runs in Docker (see below) |
| `DB_MAX_CONNS` | Connections of one server, 40 when empty. All servers together stay below the limit of Postgres, which is 100 when nobody changed it |
| `JWT_SECRET`, `OTP_HMAC_SECRET` | New and random: `openssl rand -base64 48` |
| `CHAT_MASTER_KEY` | New: `openssl rand -base64 32`. Keep a copy in a safe place. Without it no message can ever be read again |
| `ADMIN_EMAIL`, `ADMIN_PASSWORD`, `ADMIN_NAME`, `ADMIN_USERNAME` | The first admin, made at the first start. Use a password that was never used before: an old one is in the public commits |
| `SEED_DEV` | `false`, or leave it out. `true` fills the site with demo people |
| `CORS_ALLOW_ORIGINS` | The address of the site, for example `https://sunibgram.com`. Not `*` |
| `TRUSTED_PROXIES` | The addresses of the load balancer or web server in front. Without it everybody shares one address, and one person who types a wrong password can slow down the rest |
| `SMTP_*` | The email account that sends the codes. A Google Workspace account stops at 2000 emails a day, and every sign-up needs one. For the launch, use a company that sends email for apps, with SPF and DKIM set for your domain |
| `CODES_PER_DAY` | How many codes go out in a day at most, 1800 when empty. Keep it a little under the limit of the email account |
| `REDIS_ADDR`, `REDIS_PASSWORD` | Redis 8, started with the same command as in `docker-compose.yml`. The rule for a full Redis must be `volatile-lru`: `volatile-ttl` can bring old copies back. It must not be open to the internet |
| `PORT` | 8080 when empty |
| `COS_*` | See step 3 |

Leave `COS_ENDPOINT` and `SMTP_TLS` out. They are only for the storage and the mailbox on your own computer.

`docker-compose.yml` itself reads a file `.env` next to it: `POSTGRES_PASSWORD`, `POSTGRES_SHARED_BUFFERS` (a quarter of the memory of the server, for example `2GB` of 8 GB), `APP_ADDRESS` (`0.0.0.0` when the load balancer is another machine, and then only the load balancer may reach port 8080) and `PUBLIC_KLIPY_API_KEY` (optional, for GIFs).

## 2. Start it

```bash
docker compose -f docker-compose.yml up --build -d
```

Name the file. Without it Docker also reads `docker-compose.override.yml`, which is for development: it sends no real email and fills the site with demo people.

The image has the server and the website together, so there is one program and one port, 8080. The database gets its tables at the first start.

**The web server in front** (Nginx, or the load balancer of Tencent) sends everything to port 8080. For `/ws` it passes on the `Upgrade` and `Connection` headers and waits at least 90 seconds without data before it closes. It must allow uploads of 25 MB and set `X-Forwarded-For`. `/health` is the address for its check.

**More than one server:** start the same image again with the same settings. See [system_design.md](system_design.md).

Nothing is deployed by itself. The old way to Amazon is gone from GitHub.

## 3. Photos and files on Tencent Cloud (COS)

Do this in the Tencent Cloud console, region Jakarta (`ap-jakarta`).

1. **Two buckets.** One for photos: public read, private write. One for messages and event documents: private read and write. Tencent adds your account number to the name: `<name>-<APPID>`.
2. **A key that can only do this.** Make a sub-account with programming access only, no console. Allow `name/cos:PutObject`, `name/cos:GetObject` and `name/cos:DeleteObject`, for these two buckets only: `qcs::cos:ap-jakarta:uid/<APPID>:<bucket>/*`.
3. **Your own domain for the photo bucket**, for example `media.sunibgram.com`, with a certificate. On its default address Tencent downloads a photo in place of showing it, for buckets made after 1 January 2024.
   Put the CDN of Tencent in front of the bucket, on this same domain. Without it every photo and video leaves from the bucket, which costs more and is slower. In the CDN: only allow the referer of your site and an empty one, and set a traffic limit for a day that stops the domain, so a copied link cannot run up the bill.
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

6. **Try it:** change your photo, send a photo in a message, download it, and delete it again.

## 4. Before the first student

- Old keys of OpenAI, DeepSeek and Midtrans are cancelled at those companies.
- The site is registered with Komdigi as an electronic system operator (PSE).
- Somebody with legal knowledge has read the Terms and the Privacy page.
- `/health` answers `200`, an email code arrives, and the email about a new login shows your real address, not the one of the load balancer. If it does not, `TRUSTED_PROXIES` is wrong and all students share one limit.
- Two browsers with two accounts: a message appears in the other one without a reload. If it does not, `/ws` does not reach the backend.
- The changelog has the real version and date of the launch: `versions.ts` and `news.ts` in `frontend/src/lib/features/about/texts/en` and `texts/id`.
- Google Search Console knows the site and has read `https://sunibgram.com/sitemap.xml`.
- `Checks` on GitHub are green, and Dependabot alerts are on (Settings, Advanced Security).
- The database is copied every day, and you have restored one copy to see that it works: `pg_restore` into an empty database, start a server on it with the same `CHAT_MASTER_KEY`, log in, open an old message and a photo.
- The buckets keep old versions of files for up to 30 days. The database copy does not hold photos.
- A service outside the server opens `/health` every minute and writes to you when it does not answer `200`, or when the answer has the word `down` or `late`: then the site still opens, but Redis, a job or the email does not work.
- Old copies are deleted within 30 days, or deleted accounts live on in them. Say in the Privacy page how long you keep copies.
- The Privacy page names the company that runs the server, under "Where your data is". It also says that emails go through Google. Change that when you use another company.

## 5. What the Privacy page promises, and you do by hand

The privacy law (UU 27/2022) gives you 3 x 24 hours for most of these, counted from the request. Answer only emails from the BINUS address of the account.

| Somebody asks | You do |
|---|---|
| A copy of their data | Send it in a file that a computer can read, such as CSV or JSON |
| To correct their faculty, or to remove their birthday or gender | Change `users.faculty_id` or `user_profiles` in the database, then press Clear copies in Admin, or the old one shows for 5 minutes |
| To delete at once, without the 30 days | They delete the account in Settings first. Then `UPDATE users SET delete_after = now() WHERE email = '...' AND delete_after IS NOT NULL;` The job does the rest within an hour |
| (Terms) You close the account of somebody who breaks the rules | Admin, Users, the account, Close account. They are logged out, get the reason by email, and cannot log in or register again. After an appeal: Open account again. They can still ask you to delete everything: the line above, and then the email can make a new account |
| A parent to delete the account of a child | Check who is asking, then the same |

**When data leaks:** within 3 x 24 hours write to the people it is about and to the authority for personal data. Say which data, when and how it happened, and what you did.

**When the Terms or the Privacy page change:** write to every account before the change counts, and change the date on the page.
