import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { getAllReleases, parseChangelog } from "../lib/github-release.ts";

test("the repository changelog has notes for each linked version", () => {
  const markdown = readFileSync(new URL("../../CHANGELOG.md", import.meta.url), "utf8");
  const notes = parseChangelog(markdown);
  const linked = [...markdown.matchAll(/^\[([^\]]+)\]: .*\/releases\/tag\/v(.+)$/gm)];
  assert.ok(linked.length > 0);
  for (const [, version, tag] of linked) {
    assert.equal(tag, version);
    assert.ok(notes.get(version)?.length, version);
  }
  assert.ok(notes.get("0.1.10").some(line => line.includes("Chat titles")));
  assert.ok(notes.get("0.1.8").some(line => line.includes("1.0.1.0")));
});

function mockGitHub(t, tags, changelog) {
  const paths = [];
  t.mock.method(globalThis, "fetch", async (url, options) => {
    const path = new URL(url).pathname.replace("/repos/ankitdey01/notchbud/", "");
    paths.push(path);
    if (path === "releases") return Response.json(tags.map(tag_name => ({ tag_name })));
    if (path === "contents/CHANGELOG.md" && options.headers.Accept === "application/vnd.github.raw+json") {
      return changelog();
    }
    if (path.startsWith("compare/")) {
      return Response.json({ commits: [
        { commit: { message: "fix: Restore chat history" } },
        { commit: { message: "release: bump version" } },
      ] });
    }
    return new Response(null, { status: 404 });
  });
  return paths;
}

test("curated releases require no changelog or compare request", async t => {
  const paths = mockGitHub(t, ["v0.1.10", "v0.1.9"]);
  const releases = await getAllReleases();
  assert.ok(releases[0].changes.length);
  assert.deepEqual(paths, ["releases"]);
});

test("one changelog supplies exact versions, including the oldest, without overriding curated notes", async t => {
  const markdown = [
    "## [Unreleased]", "- Ignore this",
    "## [2.1.10] - 2027-01-12", "### Added", "- Paste a screenshot", "  before sending.",
    "### Fixed", "- Fixed `Ctrl+V`.",
    "## [2.1.1] - 2027-01-10", "### Fixed", "- Different version.",
    "## [0.1.10] - 2026-12-30", "- Do not override the site.",
    "## [0.0.1] - 2026-01-01", "- First release.", "", "[0.0.1]: https://example.org",
  ].join("\r\n");
  const paths = mockGitHub(t, ["v2.1.10", "v2.1.1", "v0.1.10", "v0.0.1"], () => new Response(markdown));
  const releases = await getAllReleases();
  assert.deepEqual(releases[0].changes, ["Paste a screenshot before sending.", "Fixed Ctrl+V."]);
  assert.deepEqual(releases[1].changes, ["Different version."]);
  assert.match(releases[2].changes[0], /chat errors/);
  assert.deepEqual(releases[3].changes, ["First release."]);
  assert.equal(releases[3].compareUrl, null);
  assert.deepEqual(paths, ["releases", "contents/CHANGELOG.md"]);
});

for (const [reason, response] of [
  ["missing version", () => new Response("## [2.1.10] - 2027-01-01\n- Another version")],
  ["empty section", () => new Response("## [2.1.1]\n### Fixed\n-  \n## [Unreleased]\n- Ignore")],
  ["HTTP error", () => new Response(null, { status: 404 })],
  ["network error", () => { throw new Error("offline"); }],
]) {
  test(`cleaned commits cover a changelog with ${reason}`, async t => {
    const paths = mockGitHub(t, ["v2.1.1", "v0.1.10"], response);
    const releases = await getAllReleases();
    assert.deepEqual(releases[0].changes, ["restore chat history"]);
    assert.deepEqual(paths, ["releases", "contents/CHANGELOG.md", "compare/v0.1.10...v2.1.1"]);
  });
}
