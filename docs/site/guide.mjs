import {
  cpSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { fileURLToPath } from "node:url";

const SOURCE = new URL("../src/", import.meta.url);
const PAGES = new URL("./src/content/docs/", import.meta.url);
const PUBLIC_IMAGES = new URL("./public/images/", import.meta.url);
const EDIT_URL = "https://github.com/dr460nf1r3/drakeflake/edit/main/docs/src/";
const START_PAGE = "introduction";
const ASIDES = { Note: "note", Warning: "caution" };

const read = (file) => readFileSync(new URL(file, SOURCE), "utf8");

const summary = () => read("SUMMARY.md");

const pages = () =>
  [...summary().matchAll(/\]\((.+)\.md\)/g)].map(([, page]) => page);

const address = (page) => (page === START_PAGE ? "/" : `/${page}/`);

export function sidebar() {
  const items = [];
  let siblings = items;

  for (const line of summary().split("\n")) {
    const part = line.match(/^# (.+)$/)?.[1];
    const entry = line.match(/^\s*(?:- )?\[(.+)\]\((.+)\.md\)$/);

    if (part && part !== "Summary") {
      siblings = [];
      items.push({ label: part, items: siblings });
    } else if (entry) {
      siblings.push({ label: entry[1], link: address(entry[2]) });
    }
  }

  return items;
}

function prose(line, base) {
  return line
    .replaceAll("docs/src/images/", "images/")
    .replace(
      /\]\(([\w-]+)\.md(#[^)]*)?\)/g,
      (_, page, anchor = "") => `](${base}${address(page)}${anchor})`,
    )
    .replace(/(<img [^>]*src=")images\//g, `$1${base}/images/`);
}

function body(lines, base) {
  const out = [];
  let fence = null;
  let quoted = false;

  for (const line of lines) {
    const quote = fence ? null : line.match(/^> ?(.*)$/);
    const opening =
      quote && !quoted && quote[1].match(/^\*\*(Note|Warning):\*\* (.*)$/);

    if (opening) {
      out.push(
        `:::${ASIDES[opening[1]]}[${opening[1]}]`,
        prose(opening[2], base),
      );
      quoted = true;
      continue;
    }

    if (quoted && quote) {
      out.push(prose(quote[1], base));
      continue;
    }

    if (quoted) {
      out.push(":::");
      quoted = false;
    }

    const mark = line.match(/^\s*(```|~~~)/)?.[1];
    if (mark && !fence) {
      fence = mark;
    } else if (mark === fence) {
      fence = null;
    }

    out.push(fence || mark ? line : prose(line, base));
  }

  if (quoted) {
    out.push(":::");
  }

  return out.join("\n");
}

function convert(file, base) {
  const [heading, ...lines] = read(file).split("\n");
  const title = heading.match(/^# (.+)$/)?.[1];
  if (!title) {
    throw new Error(`docs/src/${file} does not start with a "# Title" line`);
  }

  const frontmatter = [
    `title: ${JSON.stringify(title)}`,
    `editUrl: ${EDIT_URL}${file}`,
  ];
  return `---\n${frontmatter.join("\n")}\n---\n${body(lines, base)}`;
}

function writePage(page, base) {
  const name = page === START_PAGE ? "index" : page;
  writeFileSync(new URL(`${name}.md`, PAGES), convert(`${page}.md`, base));
}

function writePages(base) {
  rmSync(PAGES, { recursive: true, force: true });
  mkdirSync(PAGES, { recursive: true });

  for (const page of pages()) {
    writePage(page, base);
  }

  const images = new URL("images/", SOURCE);
  cpSync(images, new URL("images/", PAGES), { recursive: true });
  cpSync(images, PUBLIC_IMAGES, {
    recursive: true,
    filter: (path) => !path.endsWith(".png"),
  });
}

export function guide() {
  let base;

  return {
    name: "drakeflake-guide",
    hooks: {
      "astro:config:setup": ({ config }) => {
        base = config.base.replace(/\/$/, "");
        writePages(base);
      },
      "astro:server:setup": ({ server }) => {
        const files = new Map(
          pages().map((page) => [
            fileURLToPath(new URL(`${page}.md`, SOURCE)),
            page,
          ]),
        );

        server.watcher.add([...files.keys()]);
        server.watcher.on("change", (path) => {
          if (files.has(path)) {
            writePage(files.get(path), base);
          }
        });
      },
    },
  };
}
