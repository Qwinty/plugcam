import assert from "node:assert/strict";
import { test } from "node:test";
import { parse } from "../src/lib/markdown.ts";

const repoUrl = "https://github.com/Qwinty/plugcam";

test("links GitHub references in release notes and leaves surrounding punctuation in place", () => {
  assert.deepEqual(parse("- Thanks to @freefakesmile (#21), and see (#16).\n- Thanks again, @freefakesmile.", repoUrl), [
    {
      kind: "ul",
      items: [
        [
          { kind: "text", text: "Thanks to " },
          { kind: "link", text: "@freefakesmile", href: "https://github.com/freefakesmile" },
          { kind: "text", text: " (" },
          { kind: "link", text: "#21", href: `${repoUrl}/issues/21` },
          { kind: "text", text: "), and see (" },
          { kind: "link", text: "#16", href: `${repoUrl}/issues/16` },
          { kind: "text", text: ")." },
        ],
        [
          { kind: "text", text: "Thanks again, " },
          { kind: "link", text: "@freefakesmile", href: "https://github.com/freefakesmile" },
          { kind: "text", text: "." },
        ],
      ],
    },
  ]);
});

test("keeps code spans and explicit links intact", () => {
  assert.deepEqual(parse("`#21` `@user` [#21 @user](https://example.com)", repoUrl), [
    {
      kind: "p",
      inline: [
        { kind: "code", text: "#21" },
        { kind: "text", text: " " },
        { kind: "code", text: "@user" },
        { kind: "text", text: " " },
        { kind: "link", text: "#21 @user", href: "https://example.com" },
      ],
    },
  ]);
});

test("keeps email addresses, identifiers and hex colors as plain text", () => {
  const text = "user@example.com @example.com foo#12 C#12 #12suffix #abc #fff #202020";
  assert.deepEqual(parse(text, repoUrl), [{ kind: "p", inline: [{ kind: "text", text }] }]);
});

test("requires a repository URL to autolink either kind of reference", () => {
  const text = "#21 @freefakesmile";
  assert.deepEqual(parse(text), [{ kind: "p", inline: [{ kind: "text", text }] }]);
});
