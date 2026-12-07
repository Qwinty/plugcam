// Enough Markdown for release notes. The renderer treats every token as text.
export type Inline =
  | { kind: "text"; text: string }
  | { kind: "code"; text: string }
  | { kind: "strong"; inline: Inline[] }
  | { kind: "em"; inline: Inline[] }
  | { kind: "link"; text: string; href: string };

type Block = { kind: "h"; inline: Inline[] } | { kind: "p"; inline: Inline[] } | { kind: "ul" | "ol"; items: Inline[][] };

// Tokenize markup, URLs and references together so boundary checks see adjacent markup.
const INLINE = new RegExp([
  /\*\*(?<strong>.+?)\*\*|\*(?<star>.+?)\*|_(?<underscore>.+?)_/,
  /(?<!`)(?<ticks>`+)(?!`)(?<code>.+?)(?<!`)\k<ticks>(?!`)/,
  /\[(?<label>(?:[^\[\]]|\[[^\[\]]*\])+)\]\((?<href>(?:[^\s()]|\([^\s()]*\))+)\)/,
  /(?:[A-Za-z][A-Za-z0-9+.-]*:\/\/|mailto:|www\.)[^\s<>`]+/,
  /(?<![\p{L}\p{N}\p{M}_/#\\])#(?<issue>[0-9]+)(?![\p{L}\p{N}\p{M}_-])/u,
  /(?<![\p{L}\p{N}\p{M}_.@/\\])@(?<user>[A-Za-z0-9](?:[A-Za-z0-9]|-(?=[A-Za-z0-9])){0,38})(?![\p{L}\p{N}\p{M}_@-])/u,
].map((pattern) => pattern.source).join("|"), "gu");

function inline(text: string, repo?: string): Inline[] {
  const out: Inline[] = [];
  let last = 0;
  for (const match of text.matchAll(INLINE)) {
    if (match.index > last) out.push({ kind: "text", text: text.slice(last, match.index) });
    const { strong, star, underscore, code, label, href, issue, user } = match.groups!;
    const emphasis = strong ?? star ?? underscore;
    if (emphasis !== undefined) {
      out.push({ kind: strong === undefined ? "em" : "strong", inline: inline(emphasis, repo) });
    } else if (code !== undefined) {
      out.push({ kind: "code", text: code });
    } else if (href?.startsWith("https://") && href.length > "https://".length) {
      out.push({ kind: "link", text: label, href });
    } else if (repo && issue) {
      out.push({ kind: "link", text: match[0], href: `${repo}/issues/${issue}` });
    } else if (repo && user) {
      out.push({ kind: "link", text: match[0], href: `https://github.com/${user}` });
    } else {
      out.push({ kind: "text", text: match[0] });
    }
    last = match.index + match[0].length;
  }
  if (last < text.length) out.push({ kind: "text", text: text.slice(last) });
  return out;
}

export function parse(markdown: string, repo?: string): Block[] {
  const blocks: Block[] = [];
  let para: string[] = [];
  let list: { kind: "ul" | "ol"; items: string[] } | null = null;
  const flush = () => {
    if (para.length) blocks.push({ kind: "p", inline: inline(para.join(" "), repo) });
    if (list) blocks.push({ kind: list.kind, items: list.items.map((item) => inline(item, repo)) });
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
      blocks.push({ kind: "h", inline: inline(heading[1], repo) });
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
