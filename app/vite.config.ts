import { existsSync, readFileSync } from 'node:fs';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';
import { viteSingleFile } from 'vite-plugin-singlefile';

// Who runs the page, for its Impressum. Never in the repository: from the variable LEGAL_JSON or the
// untracked file legal.local.json, as {"name", "street", "city", "email"}. Without it there is none.
function legal() {
  const file = new URL('./legal.local.json', import.meta.url);
  const raw = process.env.LEGAL_JSON?.trim() || (existsSync(file) ? readFileSync(file, 'utf8') : '');
  if (!raw) return null;
  const { name, street, city, email } = JSON.parse(raw);
  if (![name, street, city, email].every((v) => typeof v === 'string' && v.trim())) throw new Error('legal.local.json or LEGAL_JSON is incomplete.');
  // Collectors of addresses find no plain one in the page.
  return { name, street, city, email: Buffer.from(email.trim()).toString('base64') };
}

// The build is one HTML file that also works opened straight from the disk. What lies beside it only
// serves the page online: version.json tells an open tab that there is a newer one.
export default defineConfig(({ command }) => {
  const build = command === 'build' ? new Date().toISOString().slice(0, 16) : 'dev';
  return {
    define: { __LEGAL__: JSON.stringify(legal()), __BUILD__: JSON.stringify(build) },
    plugins: [
      svelte(),
      viteSingleFile(),
      {
        name: 'version',
        generateBundle() {
          this.emitFile({ type: 'asset', fileName: 'version.json', source: JSON.stringify({ build }) });
        },
      },
    ],
    worker: { format: 'iife' },
    build: { target: 'es2022', chunkSizeWarningLimit: 6000 },
    // The icon lies beside the app's folder.
    server: { port: 5183, strictPort: true, fs: { allow: ['..'] } },
  };
});
