import { defineConfig } from 'vite'
import { svelte as sveltePlugin } from '@sveltejs/vite-plugin-svelte'

export default defineConfig({
  plugins: [sveltePlugin()],
  server: {
    port: 5173,
    proxy: {
      '/api': {
        target: 'http://localhost:3001',
        changeOrigin: true,
      }
    }
  },
  build: {
    target: 'esnext',
    minify: 'esbuild',
  }
})
