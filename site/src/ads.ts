// One quiet advertisement under the puzzle, never inside the coaching. Nothing is loaded,
// and no third party is contacted, unless both settings are present at build time.
// Turning it on also needs the hosts added to the Content-Security-Policy in vercel.json
// and the consent message switched on in AdSense (see README.md).

declare global {
  interface Window {
    adsbygoogle?: unknown[];
  }
}

export const adsOn = Boolean(import.meta.env.VITE_ADSENSE_CLIENT && import.meta.env.VITE_ADSENSE_SLOT);

export function mountAd(slot: HTMLElement): void {
  if (!adsOn) return;
  const client = String(import.meta.env.VITE_ADSENSE_CLIENT);
  slot.hidden = false;
  slot.textContent = 'Advertisement';
  const ins = document.createElement('ins');
  ins.className = 'adsbygoogle';
  ins.dataset.adClient = client;
  ins.dataset.adSlot = String(import.meta.env.VITE_ADSENSE_SLOT);
  ins.dataset.adFormat = 'horizontal';
  ins.dataset.fullWidthResponsive = 'true';
  slot.append(ins);
  const script = document.createElement('script');
  script.async = true;
  script.crossOrigin = 'anonymous';
  script.src = `https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js?client=${encodeURIComponent(client)}`;
  document.head.append(script);
  (window.adsbygoogle ??= []).push({});
}
