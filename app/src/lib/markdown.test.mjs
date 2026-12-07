import assert from "node:assert/strict";
import test from "node:test";
import { parse } from "./markdown.ts";

const repo = "https://github.com/example/project";
const text = (text) => ({ kind: "text", text });
const link = (text, href) => ({ kind: "link", text, href });
const issue = (number) => link("#" + number, repo + "/issues/" + number);
const mention = (name) => link("@" + name, "https://github.com/" + name);

for (const thanks of ["Thanks to ", "Спасибо "]) {
  test("links the v0.2.3 release note excerpt beginning with " + thanks.trim(), () => {
    assert.deepEqual(parse("- " + thanks + "@freefakesmile (#21).", repo), [
      { kind: "ul", items: [[text(thanks), mention("freefakesmile"), text(" ("), issue(21), text(").")]] },
    ]);
  });
}

test("keeps punctuation outside references inside and next to emphasis", () => {
  assert.deepEqual(parse("**_@freefakesmile_**,*#21*; [#22] @a-b.", repo), [
    { kind: "p", inline: [
      { kind: "strong", inline: [{ kind: "em", inline: [mention("freefakesmile")] }] },
      text(","),
      { kind: "em", inline: [issue(21)] },
      text("; ["),
      issue(22),
      text("] "),
      mention("a-b"),
      text("."),
    ] },
  ]);
});

test("keeps existing links and code spans intact", () => {
  const href = "https://example.com/a(b)?user=@account#12";
  assert.deepEqual(parse("[See #21 or @account](" + href + ") and `#21` and ``@account `#21` here``", repo), [
    { kind: "p", inline: [
      link("See #21 or @account", href),
      text(" and "),
      { kind: "code", text: "#21" },
      text(" and "),
      { kind: "code", text: "@account `#21` here" },
    ] },
  ]);
});

test("ignores reference lookalikes", () => {
  for (const source of [
    "a@b.com", "#fff", "#123abc", "foo#12", "слово#12", "#12-anchor", "/guide/#12",
    "https://example.com/?q=@account#12", "www.example.com/?q=@account#12",
    "[@account](#12)", "@-account", "@account-", "@ac--count", "@account@host",
    "@" + "a".repeat(40),
  ]) {
    assert.deepEqual(parse(source, repo), [{ kind: "p", inline: [text(source)] }], source);
  }
});

test("requires a repository to enable GitHub references", () => {
  const blocks = parse("#21 @freefakesmile [Site](https://example.com)");
  assert.deepEqual(blocks[0].inline.filter((part) => part.kind === "link"), [
    link("Site", "https://example.com"),
  ]);
});
