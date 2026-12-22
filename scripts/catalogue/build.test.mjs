import assert from "node:assert/strict";
import { test } from "node:test";
import { join, ranking } from "./build.mjs";

const page = (list) => {
  const text = `5e:["$","x",null,{"initialSkills":${JSON.stringify(list)},"totalSkills":2}]`;
  const [a, b] = [text.slice(0, 40), text.slice(40)];
  return `<script>self.__next_f.push([1,${JSON.stringify(a)}])</script><script>self.__next_f.push([1,${JSON.stringify(b)}])</script>`;
};

test("reads the ranking and leaves out what is not a repository", () => {
  const rows = ranking(
    page([
      { source: "a/b", skillId: "x", name: 'x "]', installs: 5, weeklyInstalls: [1, 2], isOfficial: true },
      { source: "a/../b", skillId: "y", name: "y", installs: 4 },
      { source: "--upload-pack=x", name: "z", installs: 3 },
      { source: "a/b", name: "w", installs: "many" },
    ]),
  );
  assert.deepEqual(rows, [{ source: "a/b", name: 'x "]', installs: 5, official: true }]);
  assert.throws(() => ranking("<html></html>"), /no ranking/);
});

test("takes everything but the count from the repository", () => {
  const rows = [
    { source: "a/b", name: "old", installs: 1, official: false },
    { source: "a/b", name: "x", installs: 9, official: true },
    { source: "a/b", name: "gone", installs: 7, official: false },
  ];
  const finding = (severity) => ({ severity });
  const skills = [
    { name: "x", place: "skills/x", description: "Does\n x.", findings: [finding("low"), finding("high")] },
    { name: "old", place: "", description: "y".repeat(500), findings: [] },
  ];
  const [x, old, ...rest] = join(rows, new Map([["a/b", skills]]));
  assert.deepEqual(rest, []);
  assert.deepEqual(x, { name: "x", description: "Does x.", source: "github:a/b", path: "skills/x", installs: 9, official: true, danger: "high" });
  assert.equal(old.danger, null);
  assert.equal(old.description.length, 401);
});
