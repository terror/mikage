import { Marked, type Token, type Tokens } from 'marked';
import { useMemo, useRef, useState } from 'react';

import {
  type Page,
  external,
  resolve,
  slug,
  until,
  visible,
} from '../lib/docs';
import { url } from '../lib/route';
import { Ghost } from './ghost';
import { Lesson } from './lesson';

const TIP = /^\[!TIP\]\s*/;

const anchor = (text: string) =>
  text
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '');

const renderer = (page: Page) =>
  new Marked({
    renderer: {
      heading({ depth, text, tokens }) {
        const id = anchor(text);
        const body = this.parser.parseInline(tokens);

        return `<h${depth} id="${id}">${body}</h${depth}>`;
      },
      link({ href, tokens }) {
        const body = this.parser.parseInline(tokens);

        if (external(href)) return `<a href="${href}">${body}</a>`;

        const { hash, path } = resolve(page.path, href);

        return `<a href="${url(slug(path))}${hash}">${body}</a>`;
      },
      table({ header, rows }) {
        const cells = (tag: string, row: Tokens.TableCell[]) =>
          row
            .map(
              ({ tokens }) =>
                `<${tag}>${this.parser.parseInline(tokens)}</${tag}>`
            )
            .join('');

        const body = rows.map((row) => `<tr>${cells('td', row)}</tr>`).join('');

        return `<div class="table"><table><thead><tr>${cells('th', header)}</tr></thead><tbody>${body}</tbody></table></div>`;
      },
    },
  });

function Code({ text }: { text: string }) {
  const [copied, setCopied] = useState(false);
  const timer = useRef(0);

  const copy = async () => {
    await navigator.clipboard.writeText(text);
    setCopied(true);
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setCopied(false), 1600);
  };

  return (
    <div className='bg-panel border-line relative mt-6 rounded-[10px] border'>
      <pre className='overflow-x-auto px-5 py-4 pr-24 font-mono text-[14px] leading-[1.7]'>
        <code>{text}</code>
      </pre>
      <button
        type='button'
        onClick={copy}
        className='bg-panel text-ink-3 hover:text-ink absolute top-1 right-1 flex h-11 items-center px-4 text-[13px] transition-colors'
      >
        <span aria-live='polite'>{copied ? 'Copied' : 'Copy'}</span>
      </button>
    </div>
  );
}

function Tip({ html }: { html: string }) {
  return (
    <aside className='mt-10 flex items-end gap-4'>
      <div className='shrink-0'>
        <Ghost size={44} follow />
      </div>
      <div
        className='bg-raised rounded-[18px] rounded-bl-[4px] px-5 py-4'
        dangerouslySetInnerHTML={{ __html: html }}
      />
    </aside>
  );
}

function Block({
  marked,
  page,
  token,
}: {
  marked: Marked;
  page: Page;
  token: Token;
}) {
  if (token.type === 'code') return <Code text={token.text} />;

  if (token.type === 'blockquote' && TIP.test(token.text)) {
    return <Tip html={marked.parse(token.text.replace(TIP, '')) as string} />;
  }

  if (token.type === 'list' && until(token.raw)) {
    const steps = (token as Tokens.List).items.map(({ text }) => ({
      html: marked.parseInline(visible(text)) as string,
      until: until(text),
    }));

    return <Lesson title={page.title} steps={steps} />;
  }

  return (
    <div
      className='contents'
      dangerouslySetInnerHTML={{ __html: marked.parser([token]) }}
    />
  );
}

export function Prose({ page }: { page: Page }) {
  const marked = useMemo(() => renderer(page), [page]);
  const tokens = useMemo(
    () => marked.lexer(page.source).filter(({ type }) => type !== 'space'),
    [marked, page]
  );

  return (
    <div className='prose'>
      {tokens.map((token, index) => (
        <Block key={index} marked={marked} page={page} token={token} />
      ))}
    </div>
  );
}
