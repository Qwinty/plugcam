// Just enough Markdown for release notes: headings, bullet and numbered lists, paragraphs,
// **bold**, *italic*, `code` and [links](https://…). Text is never parsed as HTML.

export type Inline = { kind: "text" | "strong" | "em" | "code"; text: string } | { kind: "link"; text: string; href: string };
type Block = { kind: "h"; inline: Inline[] } | { kind: "p"; inline: Inline[] } | { kind: "ul" | "ol"; items: Inline[][] };

const INLINE = /`(?<code>.+?)`|\[(?<label>.+?)\]\((?<href>https:\/\/[^\s)]+)\)|\*\*(?<strong>.+?)\*\*|\*(?<starEm>.+?)\*|_(?<underscoreEm>.+?)_/gu;
// Six-digit numeric hex colors are ambiguous with issue references. Treat them as colors.
const ISSUE = /(?<![\p{L}\p{M}\p{N}_])#(?!\d{6}(?!\d))(?<issue>\d+)(?![\p{L}\p{M}\p{N}_])/u;
const HANDLE = /(?<![\p{L}\p{M}\p{N}_])@(?<handle>[A-Za-z0-9](?:[A-Za-z0-9-]{0,37}[A-Za-z0-9])?)(?![\p{L}\p{M}\p{N}_-]|\.[\p{L}\p{N}])/u;
const INLINE_WITH_AUTOLINKS = new RegExp([INLINE.source, ISSUE.source, HANDLE.source].join("|"), INLINE.flags);

function inline(text: string, repoUrl?: string): Inline[] {
  const out: Inline[] = [];
  let last = 0;
  for (const m of text.matchAll(repoUrl ? INLINE_WITH_AUTOLINKS : INLINE)) {
    const { code, label, href, strong, starEm, underscoreEm, issue, handle } = m.groups!;
    if (m.index > last) out.push({ kind: "text", text: text.slice(last, m.index) });
    if (code) out.push({ kind: "code", text: code });
    else if (href) out.push({ kind: "link", text: label, href });
    else if (strong) out.push({ kind: "strong", text: strong });
    else if (starEm || underscoreEm) out.push({ kind: "em", text: starEm ?? underscoreEm });
    else if (issue) out.push({ kind: "link", text: m[0], href: `${repoUrl}/issues/${issue}` });
    else out.push({ kind: "link", text: m[0], href: `https://github.com/${handle}` });
    last = m.index + m[0].length;
  }
  if (last < text.length) out.push({ kind: "text", text: text.slice(last) });
  return out;
}

export function parse(markdown: string, repoUrl?: string): Block[] {
  const blocks: Block[] = [];
  let para: string[] = [];
  let list: { kind: "ul" | "ol"; items: string[] } | null = null;
  const parseInline = (text: string) => inline(text, repoUrl);
  const flush = () => {
    if (para.length) blocks.push({ kind: "p", inline: parseInline(para.join(" ")) });
    if (list) blocks.push({ kind: list.kind, items: list.items.map(parseInline) });
    para = [];
    list = null;
  };
  for (const raw of markdown.replace(/\r\n/g, "\n").split("\n")) {
    const line = raw.trim();
    const heading = line.match(/^#{1,6}\s+(.*)$/);
    const item = line.match(/^([-*]|\d+\.)\s+(.*)$/);
    if (!line) flush();
    else if (heading) {
      flush();
      blocks.push({ kind: "h", inline: parseInline(heading[1]) });
    } else if (item) {
      const kind = /\d/.test(item[1]) ? "ol" : "ul";
      if (para.length || (list && list.kind !== kind)) flush();
      list ??= { kind, items: [] };
      list.items.push(item[2]);
    } else if (list && raw.startsWith(" ")) {
      list.items[list.items.length - 1] += ` ${line}`;
    } else {
      if (list) flush();
      para.push(line);
    }
  }
  flush();
  return blocks;
}
