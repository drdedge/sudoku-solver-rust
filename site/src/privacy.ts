// The privacy page is plain HTML. This only shows the parts that depend on build settings.
import '@fontsource-variable/inter/wght.css';
import './style.css';
import { adsOn } from './ads';

const email = import.meta.env.VITE_CONTACT_EMAIL as string | undefined;
for (const el of document.querySelectorAll<HTMLElement>('[data-if]')) {
  const on = el.dataset.if === 'ads' ? adsOn : el.dataset.if === 'no-ads' ? !adsOn : Boolean(email);
  el.hidden = !on;
}
const link = document.querySelector<HTMLAnchorElement>('#contact');
if (link && email) {
  link.href = `mailto:${email}`;
  link.textContent = email;
}
