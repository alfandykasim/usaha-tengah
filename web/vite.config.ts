import tailwindcss from '@tailwindcss/vite'
import vue from '@vitejs/plugin-vue'
import { fileURLToPath, URL } from 'node:url'
import { defineConfig } from 'vite'

const apiTarget = process.env.API_TARGET ?? 'http://localhost:3000'

export default defineConfig({
  plugins: [vue(), tailwindcss()],
  resolve: { alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) } },
  // `pnpm dev` (scripts/dev.mjs) mengisi API_TARGET bila port server bergeser karena port 3000 terpakai.
  server: { proxy: { '/api': apiTarget, '/health': apiTarget } },
})
