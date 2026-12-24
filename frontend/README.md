# Sunibgram frontend

The web app of Sunibgram: Next.js (App Router), React and TypeScript. It talks to the Go API in [../backend](../backend).

## Run it

Start Postgres, Redis and the backend first (see [../CLAUDE.md](../CLAUDE.md)). Then put these in `.env.local`:

```env
NEXT_PUBLIC_API_URL=http://localhost:8080
NEXT_PUBLIC_SOCKET_URL=http://localhost:8080
API_URL=http://localhost:8080
NEXT_PUBLIC_APP_URL=
NEXT_PUBLIC_KLIPY_API_KEY=
```

`NEXT_PUBLIC_*` values are fixed when the app is built. `API_URL` is read by the Next.js server. `NEXT_PUBLIC_APP_URL` is the address in shared links (empty: the address of the page). Without the Klipy key there is no GIF button.

```bash
npm install
npm run dev      # http://localhost:3000
npm run lint
npx tsc --noEmit
npm run build
```

## Read before a change

- [../DESIGN.md](../DESIGN.md): how screens, texts and scroll lists behave.
- [CLAUDE.md](CLAUDE.md): folders, rules and the parts to reuse.

Going live: [../docs/GOING_LIVE.md](../docs/GOING_LIVE.md).
