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
