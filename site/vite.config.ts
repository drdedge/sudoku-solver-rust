import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { defineConfig, loadEnv, runnerImport, type Plugin, type UserConfig } from 'vite';

const root = fileURLToPath(new URL('.', import.meta.url));

// In development, serve api/read.ts the way Vercel does in production: a web-standard
// handler that takes a Request and returns a Response.
function devApi(): Plugin {
  return {
    name: 'dev-api',
    apply: 'serve',
    configureServer(server) {
      Object.assign(process.env, loadEnv(server.config.mode, server.config.root, ['ANTHROPIC_', 'CLAUDE_', 'READS_']));
      server.middlewares.use('/api/read', async (req, res) => {
        try {
          const chunks: Buffer[] = [];
          for await (const chunk of req) chunks.push(chunk as Buffer);
          const headers = new Headers();
          for (const [name, value] of Object.entries(req.headers)) if (typeof value === 'string') headers.set(name, value);
          const { POST } = await server.ssrLoadModule('/api/read.ts');
          const response: Response =
            req.method === 'POST'
              ? await POST(new Request(`http://${req.headers.host}/api/read`, { method: 'POST', headers, body: Buffer.concat(chunks) }))
              : new Response(null, { status: 405 });
          res.statusCode = response.status;
          response.headers.forEach((value, name) => res.setHeader(name, value));
          res.end(await response.text());
        } catch {
          res.statusCode = 500;
          res.end();
        }
      });
    },
  };
}

// Locally, `npm run preview` sends the same headers as vercel.json (the Content-Security-Policy
// above all), so a page that breaks them is caught by test/e2e.mjs before it is deployed.
// `npm run dev` also answers clean addresses such as /privacy and /learn/x-wing, as Vercel does.
function likeVercel(): Plugin {
  const { headers } = JSON.parse(readFileSync(new URL('vercel.json', import.meta.url), 'utf8')) as {
    headers: { source: string; headers: { key: string; value: string }[] }[];
  };
  const everywhere = headers.find((h) => h.source === '/(.*)')?.headers ?? [];
  return {
    name: 'like-vercel',
    configureServer(server) {
      server.middlewares.use((req, _res, next) => {
        const path = (req.url ?? '').split('?')[0];
        if (/^\/[\w/-]+$/.test(path) && existsSync(join(root, `${path}.html`))) req.url = `${path}.html`;
        next();
      });
    },
    configurePreviewServer(server) {
      server.middlewares.use((_req, res, next) => {
        for (const h of everywhere) res.setHeader(h.key, h.value);
        next();
      });
    },
  };
}

// <!-- @header --> and <!-- @footer --> in a page stand for the files in partials/.
function partials(): Plugin {
  return {
    name: 'partials',
    transformIndexHtml: {
      order: 'pre',
      handler: (html) => html.replace(/[ \t]*<!-- @(\w+) -->\n?/g, (_, name: string) => readFileSync(join(root, 'partials', `${name}.html`), 'utf8')),
    },
  };
}

// robots.txt always; sitemap.xml when the site's address is known (SITE_URL, or the
// production address Vercel gives the build).
function forSearchEngines(pages: string[]): Plugin {
  const host = process.env.SITE_URL || (process.env.VERCEL_PROJECT_PRODUCTION_URL && `https://${process.env.VERCEL_PROJECT_PRODUCTION_URL}`);
  const site = host?.replace(/\/$/, '');
  return {
    name: 'for-search-engines',
    apply: 'build',
    generateBundle() {
      const robots = ['User-agent: *', 'Allow: /', 'Disallow: /api/'];
      if (site) {
        robots.push(`Sitemap: ${site}/sitemap.xml`);
        const urls = pages.map((p) => (p === 'index.html' ? site : `${site}/${p.replace(/\.html$/, '')}`));
        this.emitFile({
          type: 'asset',
          fileName: 'sitemap.xml',
          source: `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls.map((u) => `  <url><loc>${u}</loc></url>`).join('\n')}\n</urlset>\n`,
        });
      }
      this.emitFile({ type: 'asset', fileName: 'robots.txt', source: robots.join('\n') + '\n' });
    },
  };
}

// The trick pages are written from src/lessons.ts before anything else happens, so they are
// there for dev, build and tests alike. The script is TypeScript that imports from src/, so
// Vite runs it rather than this file importing it.
export default defineConfig(async (): Promise<UserConfig> => {
  const { module } = await runnerImport<typeof import('./scripts/lesson-pages')>(join(root, 'scripts/lesson-pages.ts'), {
    root,
    configFile: false,
    logLevel: 'error',
  });
  const pages = ['index.html', 'privacy.html', ...module.writeLessonPages(root)];
  return {
    appType: 'mpa',
    plugins: [devApi(), likeVercel(), partials(), forSearchEngines(pages)],
    build: {
      target: 'es2022',
      rollupOptions: {
        input: Object.fromEntries(pages.map((p) => [p.replace(/\.html$/, ''), join(root, p)])),
      },
    },
  };
});
