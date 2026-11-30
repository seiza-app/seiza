# Seiza website

The product website: the home page, Why it works (the research behind the features, from PLAN §12) and Privacy (from `PRIVACY.md`). Built with Nuxt and prerendered to static files, served by a Cloudflare Worker with no server code.

The design came from the mock-ups in `prototypes/website` (D, "Together").

## Develop

From the repository root:

```bash
pnpm dev:website
```

## How it fits together

- `app/layouts/default.vue`: everything around the pages: the canvas sky, the frame and its corner readouts, the constellation navigator, and the scroller the sections sit in. Each section with a `data-name` becomes a star on the navigator.
- `app/utils/sky.js`: the canvas sky (stars, the Milky Way, the week's constellation, shooting stars, and light pollution as a sunset-like glow).
- `app/composables/useLock.ts`: whether you're locked in, shared by the hero's switch, the session readout and the sky. Scrolling past the hero, or opening a reading page, locks in once by itself.
- `app/components/home/`: the home page's sections. Their demos (the four levels, the redirect page's countdown, satellites) are made up and run in the page only.
- `app/assets/css/`: the styles, in cascade order (see `nuxt.config.ts`). `theme.css` follows the apps' reticle look: lit corner ticks on what you can click (`.btn`, `.key`), which close in on hover; quiet hairline panels with logbook headings for what you only read (`.hud`); mono uppercase for readouts only.

Everything respects `prefers-reduced-motion`: the sky stops moving and the animations end at once.

## Build

```bash
pnpm --filter @lock-in/website generate
```

This writes the static site to `.output/public`, including a `404.html` for unknown addresses.

## Search engines and link previews

Each page sets its title and description with `usePageSeo`. `app.vue` adds the canonical address and the link preview, whose image is `public/og.jpg` (1200×630): a screenshot of the home page's hero with the sky cleared, with the nav, readouts and navigator hidden. `public/sitemap.xml` lists every page, so add new pages there too. The 404 page is `noindex`.

## Deploy (Cloudflare Workers)

`wrangler.jsonc` describes a Worker that only serves the files in `.output/public` (static assets, no script) and answers unknown addresses with the 404 page.

To deploy from GitHub with Workers Builds, in the Cloudflare dashboard go to **Workers & Pages › Create › Import a repository**, pick this repository, name the Worker `seiza` (it has to match `name` in `wrangler.jsonc`), and set:

- **Root directory:** `apps/website`
- **Build command:** `cd ../.. && pnpm install --frozen-lockfile && pnpm --filter @lock-in/website generate`
- **Deploy command:** `npx wrangler deploy` (the default)
- **Build watch paths** (optional, so app-only changes don't redeploy the site): `apps/website/*`, `pnpm-lock.yaml`

The build needs Node 22 or later. If the first build uses an older one, add a `NODE_VERSION` variable set to `22` under the Worker's build settings.

The domain, `getseiza.app`, is set in `wrangler.jsonc`, so the first deploy attaches it to the Worker. It needs to be a zone on the same Cloudflare account, which it is when it was bought through Cloudflare.
