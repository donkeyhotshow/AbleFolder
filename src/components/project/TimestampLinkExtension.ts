/**
 * TipTap extension: detect timestamps (e.g. 2:30 or 1:15:45) in notes and make them clickable to seek the audio player.
 * From ablet/Ableton-Hub idea (MAKID-style timestamp links).
 */

import { Extension } from '@tiptap/core';
import { Plugin, PluginKey, EditorState } from '@tiptap/pm/state';
import { EditorView, Decoration, DecorationSet } from '@tiptap/pm/view';
import { Node } from '@tiptap/pm/model';

const TIMESTAMP_REGEX = /(?:(\d{1,2}):)?(\d{1,2}):(\d{2})/g;

export interface TimestampLinkOptions {
  HTMLClass?: string;
  onClick?: (seconds: number) => void;
}

export const TimestampLinkExtension = Extension.create<TimestampLinkOptions>({
  name: 'timestampLink',

  addOptions() {
    return {
      HTMLClass: 'timestamp-link',
      onClick: () => {},
    };
  },

  addProseMirrorPlugins() {
    const { onClick, HTMLClass } = this.options;

    return [
      new Plugin({
        key: new PluginKey('timestampLink'),
        props: {
          handleClick(_view: EditorView, _pos: number, event: MouseEvent) {
            const target = event.target as HTMLElement;
            const el =
              target.closest?.('.timestamp-link') ??
              (target.classList?.contains('timestamp-link') ? target : null);
            if (!el) return false;
            const sec = (el as HTMLElement).getAttribute?.('data-timestamp');
            if (sec != null) {
              event.preventDefault();
              const seconds = parseInt(sec, 10);
              if (!Number.isNaN(seconds)) onClick?.(seconds);
              return true;
            }
            return false;
          },
          decorations(state: EditorState) {
            const decorations: Decoration[] = [];
            const doc = state.doc;

            doc.descendants((node: Node, pos: number) => {
              if (!node.isText || !node.text) return;

              const text = node.text;
              TIMESTAMP_REGEX.lastIndex = 0;
              let match;

              while ((match = TIMESTAMP_REGEX.exec(text)) !== null) {
                const fullMatch = match[0];
                const hours = match[1] ? parseInt(match[1], 10) : 0;
                const minutes = parseInt(match[2], 10);
                const secGroup = parseInt(match[3], 10);
                const totalSeconds = hours * 3600 + minutes * 60 + secGroup;

                if (secGroup < 60 && minutes < 60) {
                  const start = pos + match.index;
                  const end = start + fullMatch.length;
                  decorations.push(
                    Decoration.inline(start, end, {
                      class: HTMLClass ?? 'timestamp-link',
                      'data-timestamp': String(totalSeconds),
                    })
                  );
                }
              }
            });

            return DecorationSet.create(doc, decorations);
          },
        },
      }),
    ];
  },
});
