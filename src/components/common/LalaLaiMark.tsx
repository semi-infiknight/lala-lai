// Lala Lai brand mark — the theatre-L icon (劇団ララライ / Gekidan Rararai).
// The artwork is provided per UI theme (dark / navy / light, generated from
// docs/design/lala-lai-icon-theatre-original-1024.png — see docs/design/brand.md)
// and this component follows the applied data-theme, so the mark recolours with
// the desk. The bundled OS app icon is the dark variant.

import { useEffect, useState } from "react";

const ICONS: Record<string, string> = {
  dark: "/lala-lai-icon-dark.png",
  navy: "/lala-lai-icon-navy.png",
  light: "/lala-lai-icon-light.png",
};

function currentTheme(): string {
  const t = document.documentElement.getAttribute("data-theme");
  return t === "navy" || t === "light" ? t : "dark";
}

export function LalaLaiMark({ size = 20 }: { size?: number }) {
  const [theme, setTheme] = useState(currentTheme);

  useEffect(() => {
    const observer = new MutationObserver(() => setTheme(currentTheme()));
    observer.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
    return () => observer.disconnect();
  }, []);

  return (
    <img
      src={ICONS[theme]}
      width={size}
      height={size}
      alt="Lala Lai 劇団ララライ"
      aria-label="Lala Lai 劇団ララライ"
      style={{ display: "block" }}
    />
  );
}
