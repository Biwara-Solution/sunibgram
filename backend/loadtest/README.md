# Load test

Acts like students who use the app at the same time. Needs [k6](https://k6.io). Never point it at the live site: it writes posts, likes and messages.

1. Start a backend on an **empty** database and its own Redis, with `SEED_DEV=false` and `TRUSTED_PROXIES` set to the address k6 comes from. Each student then has an address of their own, like in real life.
2. Fill the database, which takes a few minutes: `psql ... -v ON_ERROR_STOP=1 -f seed.sql`. It makes 10,000 students and 200,000 posts.
3. Sign the students in. k6 makes the tokens itself, so the test does not measure passwords:
   `seq 1001 11000 | awk '{print "SET session:load-" $1 " " $1 " EX 86400"}' | redis-cli --pipe`
4. Run it, with the `JWT_SECRET` of that backend in the environment:

```bash
k6 run --include-system-env-vars -e STUDENTS=300 students.js
k6 run --include-system-env-vars -e STUDENTS=1000 students.js
k6 run --include-system-env-vars -e STUDENTS=1000 -e PLAN=rush students.js
k6 run --include-system-env-vars -e STUDENTS=1000 -e HOLD=30m students.js
k6 run --include-system-env-vars -e PLAN=climb students.js
```

`HOST` is `127.0.0.1:8090` when empty.

5. Check the numbers afterwards: `psql ... -f counts.sql`. Every line has to be 0.

It passes when 95 of 100 answers are faster than 200 ms for For you, 500 ms for other pages and 800 ms for writing, fewer than 1 of 100 fail, and no live connection drops.
