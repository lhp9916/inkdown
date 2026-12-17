import { Editor, rootCtx, defaultValueCtx } from "@milkdown/core";
import { commonmark } from "@milkdown/preset-commonmark";
import { gfm } from "@milkdown/preset-gfm";
import { math } from "@milkdown/plugin-math";
import { prism } from "@milkdown/plugin-prism";
import { history } from "@milkdown/plugin-history";
import { listener, listenerCtx } from "@milkdown/plugin-listener";

export type MarkdownListener = (markdown: string) => void;

export async function createEditor(
  container: HTMLElement,
  markdown: string,
  onChange: MarkdownListener,
): Promise<Editor> {
  const editor = new Editor()
    .config((ctx) => {
      ctx.set(rootCtx, container);
      ctx.set(defaultValueCtx, markdown);
      ctx.update(listenerCtx, (listeners) => {
        listeners.markdownUpdated((_, currentMarkdown) => {
          onChange(currentMarkdown);
        });
        return listeners;
      });
    })
    .use(commonmark)
    .use(gfm)
    .use(history)
    .use(math)
    .use(prism);

  editor.use(listener);

  await editor.create();
  return editor;
}
