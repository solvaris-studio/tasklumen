// The part of Markdown that CHANGELOG.md, PRIVACY.md and `text/` use: headings, paragraphs, lists,
// fenced code, `code`, **bold**, *emphasis* and links. HTML in the text is shown, never passed on.

export const escape = (text) =>
  text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');

const slug = (text) =>
  text
    .toLowerCase()
    .replace(/[^\p{L}\p{N}]+/gu, '-')
    .replace(/^-|-$/g, '');

/** One line of text. `link` turns an address of the source into one of the site. */
export function inline(text, { link = (to) => to } = {}) {
  // Code comes first, because nothing inside it means anything.
  return text
    .split(/(`[^`]+`)/)
    .map((part) => {
      if (/^`[^`]+`$/.test(part)) return `<code dir="ltr">${escape(part.slice(1, -1))}</code>`;
      return escape(part)
        .replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>')
        .replace(/(^|[^*\w])\*([^*\s][^*]*)\*(?![*\w])/g, '$1<em>$2</em>');
    })
    .join('')
    .replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, words, to) => `<a href="${escape(link(to))}">${words}</a>`);
}

/**
 * A whole text. `level` is added to every heading, so that a text can stand under a heading of the
 * page. A heading takes its address from `{#name}` at its end, or from its words.
 */
export function markdown(source, { level = 0, link, prefix = '' } = {}) {
  const lines = source.replaceAll('\r\n', '\n').split('\n');
  const words = (parts) => inline(parts.join(' '), { link });
  const out = [];
  let at = 0;

  while (at < lines.length) {
    const line = lines[at];
    if (line.trim() === '') {
      at += 1;
      continue;
    }
    if (line.startsWith('```')) {
      const end = lines.indexOf('```', at + 1);
      if (end < 0) throw new Error(`The code after "${line}" has no end`);
      out.push(`<pre dir="ltr" tabindex="0"><code>${escape(lines.slice(at + 1, end).join('\n'))}</code></pre>`);
      at = end + 1;
      continue;
    }
    const heading = /^(#{1,5}) (.+?)(?: \{#([\w-]+)\})?$/.exec(line);
    if (heading) {
      const size = heading[1].length + level;
      const id = prefix + (heading[3] ?? slug(heading[2]));
      out.push(`<h${size} id="${id}">${words([heading[2]])}</h${size}>`);
      at += 1;
      continue;
    }
    if (line.startsWith('- ')) {
      const items = [];
      while (at < lines.length && /^(- | {2,}\S)/.test(lines[at])) {
        if (lines[at].startsWith('- ')) items.push([lines[at].slice(2)]);
        else items.at(-1).push(lines[at].trim());
        at += 1;
      }
      out.push(`<ul>\n${items.map((item) => `<li>${words(item)}</li>`).join('\n')}\n</ul>`);
      continue;
    }
    const paragraph = [];
    while (at < lines.length && lines[at].trim() !== '' && !/^(- |#{1,5} |```)/.test(lines[at])) {
      paragraph.push(lines[at].trim());
      at += 1;
    }
    out.push(`<p>${words(paragraph)}</p>`);
  }
  return out.join('\n');
}
