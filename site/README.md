# notchbud website

The Next.js app in this directory serves [notchbud.vercel.app](https://notchbud.vercel.app). The desktop app embeds the separate [island UI](../ui).

## Local development

Run these commands from the repository root with Node.js 24 and npm.

```sh
cd site
npm ci
npm run dev
```

Use a Clerk development instance for authentication. Keep `NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY` and `CLERK_SECRET_KEY` in an untracked `.env.local` here. An optional `GITHUB_TOKEN` raises the rate limit for release lookups.

Run `npm run build` followed by `npm test` to check the production output.

## Deployment

The existing Vercel project `notchbud` builds from `site/`. Push site changes to `master` for production or to another branch for a preview. Vercel skips unaffected projects. The ignored build step also compares this directory against the previous deployment so a push with multiple commits includes earlier site edits.

## Agent discovery and verification

The homepage supports `Accept: text/markdown` (and normal HTML), with quality
values and `Vary: Accept`. Unknown page paths return Markdown 404s when requested.
Keep the page/resource inventory in `proxy.ts` aligned when adding routes.
Public machine resources bypass Clerk; sign-in and Clerk's own proxy retain their
existing middleware.

- `/llms.txt`: when-to-use guidance and resource links.
- `/index.md`: readable product overview.
- `/api/download`: existing installer redirect, with releases-page fallback.
- `/sitemap.xml`, `/robots.txt`: public page discovery. Update sitemap lastmod
  when page content changes; do not regenerate it using the current request time.

Run with Node 22.18+ (native TypeScript stripping) or Node 24:

```sh
npm run build
npm test
npm start -- --hostname 127.0.0.1
# In another terminal:
BASE_URL=http://127.0.0.1:3000 npm run test:endpoints
```

Full endpoint checks require the deployment's Clerk environment. Without it,
`MACHINE_ONLY=1` checks every public machine endpoint; production HTML is still
checked from build artifacts by `npm test`. Run the full suite against the Vercel
preview before merging, including a real Google sign-in smoke test. No credentials
are committed or needed for the Markdown discovery resources.

Search indexing and rankings require deployment and search-engine recrawling; submit the sitemap in
Search Console and rerun the readiness audit after deployment.
