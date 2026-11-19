import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

// https://vite.dev/config/
export default defineConfig({
  plugins: [react()],
  base: './', // Relative paths for GitHub Pages static compatibility
  server: {
    port: 5173,
    host: true,
  },
  build: {
    chunkSizeWarningLimit: 8000,
  },
  // @ts-expect-error vitest config field
  test: {
    globals: true,
    environment: 'node',
  },
})
