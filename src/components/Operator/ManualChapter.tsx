// Rendered in its own chunk so react-markdown + remark-gfm stay out of the
// main bundle — OperatorManual lazy-loads this module.
import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";
import { openExternalUrl } from "../../lib/commands";

export default function ManualChapter({
  content, onNavigate, onError,
}: {
  content: string;
  onNavigate: (href: string) => void;
  onError: (message: string) => void;
}) {
  return (
    <Markdown remarkPlugins={[remarkGfm]} components={{ a: ({ href, children }) => <a href={href}
      onClick={event => {
        event.preventDefault();
        if (!href) return;
        if (/^https?:\/\//i.test(href)) {
          void openExternalUrl(href).catch((e) => onError(String(e)));
          return;
        }
        onNavigate(href);
      }}>{children}</a> }}>{content}</Markdown>
  );
}
