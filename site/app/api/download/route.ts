import { connection } from "next/server";
import { redirect } from "next/navigation";
import { getLatestRelease, RELEASES_URL } from "@/lib/github-release";

export async function GET() {
  // Request-time, because Next 16 prerenders this handler at build time and
  // ignores `revalidate` for route handlers — the baked redirect then points
  // at whichever release was latest during the last deploy. The GitHub
  // lookup shares the download page's cache in getLatestRelease.
  await connection();
  const latest = await getLatestRelease();
  redirect(latest?.assetUrl ?? RELEASES_URL);
}
