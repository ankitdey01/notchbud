// Resolves the latest notchbud installer from GitHub releases.
// The site can build before the matching GitHub release finishes publishing.
// Share a short refresh window across both pages and the installer redirect.
const RELEASE_CACHE_SECONDS = 300;
const OWNER = "ankitdey01";
const REPO = "notchbud";

export const RELEASES_URL = `https://github.com/${OWNER}/${REPO}/releases`;

export type ReleaseAsset = { name: string; browser_download_url: string };

export type ReleaseInfo = {
  tag: string;
  name: string;
  publishedAt: string;
  htmlUrl: string;
  assetUrl: string | null;
  compareUrl: string | null;
  changes: string[];
};

function pickSetupAsset(assets: ReleaseAsset[]): ReleaseAsset | undefined {
  const exes = assets.filter((a) => /\.exe$/i.test(a.name));
  return (
    exes.find((a) => /setup/i.test(a.name)) ??
    exes.find((a) => /notchbud/i.test(a.name)) ??
    exes[0]
  );
}

function headers() {
  return {
    Accept: "application/vnd.github+json",
    "User-Agent": `notchbud-web/${process.env.VERCEL_GIT_COMMIT_SHA?.slice(0, 8) || "local"}`,
    ...(process.env.GITHUB_TOKEN ? { Authorization: `Bearer ${process.env.GITHUB_TOKEN}` } : {}),
  };
}

export async function getLatestRelease(): Promise<{ tag: string; assetUrl: string } | null> {
  try {
    const res = await fetch(`https://api.github.com/repos/${OWNER}/${REPO}/releases/latest`, {
      headers: headers(),
      next: { revalidate: RELEASE_CACHE_SECONDS },
    });
    if (!res.ok) return null;
    const data = await res.json();
    const assets: ReleaseAsset[] = data.assets ?? [];
    // No unvalidated fallback: if no .exe exists, return null so callers
    // fall back to the releases page instead of serving a checksum, archive,
    // or other non-installer asset as the download.
    const asset = pickSetupAsset(assets);
    if (!asset) return null;
    return { tag: data.tag_name ?? "", assetUrl: asset.browser_download_url };
  } catch {
    return null;
  }
}

// Website-specific notes take precedence over CHANGELOG.md and commit subjects.
const CURATED_CHANGES: Record<string, string[]> = {
  "v0.1.10": [
    "chat errors appear alongside partial replies and stay visible when you reopen the chat",
    "we removed the retry button. if a reply hits the model’s limit, ask notchbud to continue",
    "if groq rejects your key, you can read the error before going back to reconnect",
    "chat titles use a successful reply even when an earlier request failed",
  ],
  "v0.1.9": [
    "paste an image with ctrl+v in home or chat, then preview, replace or remove it before sending",
    "pressing send while an image loads no longer clears your draft",
    "switching chats during a screenshot no longer attaches it to the wrong chat",
    "the taller island gives chat history more room",
    "the uninstaller asks before deleting your chats, saved sign-in and settings",
    "the updater only offers an installer that matches the announced version",
  ],
  "v0.1.8": [
    "notchbud summarizes older messages to fit your model’s limits and keeps the full chat in history",
    "custom and local models can now name chats based on the topic",
    "the send button turns into stop while a reply is coming in",
    "try again if a reply gets interrupted or reaches the model’s output limit",
    "if a retry fails, you keep the original answer",
    "checks for model limits through ollama’s local api no longer include your api key",
  ],
  "v0.1.7": [
    "connect a custom openai-compatible endpoint, not just groq — stepped setup with model discovery",
    "keyless local servers work; remote urls need https, http stays localhost-only",
    "switching providers keeps your chat; keys never reach the island's javascript",
    "auto-updates now prefer the versioned installer asset",
  ],
  "v0.1.6": [
    "the webview now sleeps after 5 idle seconds and wakes on hover, so idle memory stays low",
    "replies keep running while you browse the island, with a notification when a hidden reply finishes",
    "fixed a missed reply piece when the island closes mid-stream",
  ],
  "v0.1.5": ["version bump and a fresh installer — no app changes"],
  "v0.1.4": [
    "the app now checks github releases and updates itself",
    "refreshed readme, screenshots, and contributing guide",
  ],
  "v0.1.3": [
    "first public release: a floating island on top of your screen — hover to open it",
    "streaming answers from groq, billed to your own api key",
    "saved chats with auto titles, plus notifications when replies land",
    "screenshot questions about anything visible on your screen",
    "sealed key storage, a per-user installer, and release builds from CI",
  ],
};

// Keep a Changelog uses a level-two heading per version. Category headings
// separate groups of bullets but the release page shows one flat list.
export function parseChangelog(markdown: string): Map<string, string[]> {
  const versions = new Map<string, string[]>();
  for (const section of markdown.split(/^##[ \t]+/m).slice(1)) {
    const [heading, ...lines] = section.split(/\r?\n/);
    const version = heading.match(/^\[v?(\d+\.\d+\.\d+(?:[-+][\w.+-]+)?)\](?:\s|$)/i)?.[1];
    if (!version) continue;

    const changes: string[] = [];
    let continuing = false;
    for (const line of lines) {
      const text = line.trimEnd().replace(/`([^`]+)`/g, "$1");
      const bullet = text.match(/^[-*]\s+(.+)/);
      if (bullet) {
        changes.push(bullet[1]);
        continuing = true;
      } else if (continuing && /^\s+\S/.test(text)) {
        changes[changes.length - 1] += " " + text.trimStart();
      } else {
        continuing = false;
      }
    }
    if (changes.length) versions.set(version, changes);
  }
  return versions;
}

async function fetchChangelog(): Promise<Map<string, string[]>> {
  try {
    // Read the default branch so changelog-only updates don't require a site build.
    const res = await fetch(`https://api.github.com/repos/${OWNER}/${REPO}/contents/CHANGELOG.md`, {
      headers: { ...headers(), Accept: "application/vnd.github.raw+json" },
      next: { revalidate: RELEASE_CACHE_SECONDS },
    });
    if (res.ok) return parseChangelog(await res.text());
  } catch {
    // A missing or unavailable changelog must not hide published releases.
  }
  return new Map();
}

// Turn raw commit subjects into calm one-liners: merge noise and
// release/version bumps are dropped, conventional prefixes are stripped,
// and only the first few survive.
function summarizeCommits(messages: string[]): string[] {
  const out: string[] = [];
  for (const full of messages) {
    const lines = full.split("\n");
    let subject = lines[0].trim();
    if (/^merge pull request/i.test(subject)) {
      subject = lines.slice(1).map((l) => l.trim()).find((l) => l.length > 0) ?? "";
    }
    subject = subject.replace(/^[a-z]+(\([^)]*\))?(!)?:\s+/i, "").trim();
    if (!subject || /^(release|bump|version)\b/i.test(subject) || /^v?\d+\.\d+/.test(subject)) continue;
    subject = subject.charAt(0).toLowerCase() + subject.slice(1);
    if (!out.includes(subject)) out.push(subject);
    if (out.length >= 6) break;
  }
  return out;
}

async function compareChanges(base: string, head: string): Promise<string[]> {
  try {
    const res = await fetch(`https://api.github.com/repos/${OWNER}/${REPO}/compare/${base}...${head}`, {
      headers: headers(),
    });
    if (!res.ok) return [];
    const data = await res.json();
    const messages = Array.isArray(data.commits)
      ? data.commits.map((c: { commit?: { message?: string } }) => c.commit?.message ?? "").filter(Boolean)
      : [];
    // Compare lists oldest first; newest reads better on top.
    return summarizeCommits(messages.reverse());
  } catch {
    return [];
  }
}

// Every published release, newest first, for the /releases page.
// Only fetch the changelog if needed, and share it across all missing tags.
export async function getAllReleases(): Promise<ReleaseInfo[]> {
  try {
    const res = await fetch(`https://api.github.com/repos/${OWNER}/${REPO}/releases?per_page=100`, {
      headers: headers(),
      next: { revalidate: RELEASE_CACHE_SECONDS },
    });
    if (!res.ok) return [];
    const data = await res.json();
    if (!Array.isArray(data)) return [];
    const releases = data.filter((r) => !r.draft);
    const out: ReleaseInfo[] = [];
    let changelog: Map<string, string[]> | undefined;
    for (let i = 0; i < releases.length; i++) {
      const r = releases[i];
      const tag: string = r.tag_name ?? "";
      let changes = Object.hasOwn(CURATED_CHANGES, tag) ? CURATED_CHANGES[tag] : [];
      if (!changes.length) {
        changelog ??= await fetchChangelog();
        changes = changelog.get(tag.replace(/^v/i, "")) ?? [];
      }
      // The oldest entry has no predecessor to compare against.
      const older: string | undefined = releases[i + 1]?.tag_name;
      if (!changes.length && older) changes = await compareChanges(older, tag);
      out.push({
        tag,
        name: r.name ?? tag,
        publishedAt: r.published_at ?? "",
        htmlUrl: r.html_url ?? RELEASES_URL,
        assetUrl: pickSetupAsset((r.assets ?? []) as ReleaseAsset[])?.browser_download_url ?? null,
        compareUrl: older ? `https://github.com/${OWNER}/${REPO}/compare/${older}...${tag}` : null,
        changes,
      });
    }
    return out;
  } catch {
    return [];
  }
}
