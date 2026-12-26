# Load test

Acts like students who use the app at the same time. Needs [k6](https://k6.io). Never point it at the live site: it writes posts, likes and messages.

1. Start a server on an **empty** database and its own Redis, with `SEED_DEV=false` and `TRUSTED_PROXIES` set to the address k6 comes from. Each student then has an address of their own, like in real life.
2. Fill the database, which takes a few minutes, with the `CHAT_MASTER_KEY` of that server in the environment: `psql ... -v ON_ERROR_STOP=1 $(node key.js) -f seed.sql`. It makes 10,000 students, who are signed in for a day, and 200,000 posts, with the messages, notices and seen posts that belong to them. k6 makes the tokens itself, so the test does not measure passwords.
3. Run it, with the `JWT_SECRET` of that server in the environment:

```bash
k6 run --include-system-env-vars -e STUDENTS=300 students.js
k6 run --include-system-env-vars -e STUDENTS=1000 students.js
k6 run --include-system-env-vars -e STUDENTS=1000 -e PLAN=rush students.js
k6 run --include-system-env-vars -e STUDENTS=1000 -e HOLD=30m students.js
k6 run --include-system-env-vars -e PLAN=climb students.js
k6 run --include-system-env-vars -e POST=<id of a public post> busy_post.js
```

`HOST` is `127.0.0.1:8090` when empty. Two servers: `-e HOST=one:8080,two:8080`.

4. Check the numbers afterwards: `psql ... -f counts.sql`. It has to answer with no rows.

It passes when 95 of 100 answers are faster than 200 ms for For you, 500 ms for other pages and 800 ms for writing, fewer than 1 of 100 fail, and no live connection drops.
