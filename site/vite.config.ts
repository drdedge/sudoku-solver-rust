import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { defineConfig, loadEnv, type Plugin } from 'vite';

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
// `npm run dev` also answers the clean address /privacy, as Vercel does.
function likeVercel(): Plugin {
  const { headers } = JSON.parse(readFileSync(new URL('vercel.json', import.meta.url), 'utf8')) as {
    headers: { source: string; headers: { key: string; value: string }[] }[];
  };
  const everywhere = headers.find((h) => h.source === '/(.*)')?.headers ?? [];
  return {
    name: 'like-vercel',
    configureServer(server) {
      server.middlewares.use((req, _res, next) => {
        if (req.url === '/privacy') req.url = '/privacy.html';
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

export default defineConfig({
  plugins: [devApi(), likeVercel()],
  build: {
    target: 'es2022',
    rollupOptions: {
      input: {
        index: fileURLToPath(new URL('index.html', import.meta.url)),
        privacy: fileURLToPath(new URL('privacy.html', import.meta.url)),
      },
    },
  },
});
