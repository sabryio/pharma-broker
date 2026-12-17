import { defineConfig } from 'vite'
import { devtools } from '@tanstack/devtools-vite'
import viteReact from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'

import { tanstackRouter } from '@tanstack/router-plugin/vite'
import { fileURLToPath, URL } from 'node:url'

// https://vitejs.dev/config/
export default defineConfig({
  plugins: [
    devtools(),
    tanstackRouter({
      target: 'react',
      autoCodeSplitting: true,
    }),
    viteReact({
      babel: {
        plugins: ['babel-plugin-react-compiler'],
      },
    }),
    tailwindcss(),
  ],
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
      '@contract': fileURLToPath(new URL('./contract/src', import.meta.url)),
    },
  },
  // `vite preview` serves the built app, so it needs the same three proxies as the dev server:
  // without them a preview build talks to itself and every screen is an empty state.
  preview: {
    proxy: {
      '/api': { target: process.env.API_URL || 'http://127.0.0.1:8000', changeOrigin: true },
      '/login': { target: process.env.API_URL || 'http://127.0.0.1:8000', changeOrigin: true },
      '/logout': { target: process.env.API_URL || 'http://127.0.0.1:8000', changeOrigin: true },
    },
  },
  server: {
    host: '0.0.0.0',
    port: 3000,
    watch: {
      usePolling: true, // Required for Docker on Windows
    },
    hmr: {
      clientPort: 3000, // Ensure HMR works through Docker port mapping
    },
    proxy: {
      '/api': {
        target: process.env.API_URL || 'http://127.0.0.1:8000',
        changeOrigin: true,
      },
      // The login page is the server's, not the app's: a 401 sends the browser here, so in
      // development it has to reach the server rather than the SPA's router.
      '/login': {
        target: process.env.API_URL || 'http://127.0.0.1:8000',
        changeOrigin: true,
      },
      '/logout': {
        target: process.env.API_URL || 'http://127.0.0.1:8000',
        changeOrigin: true,
      },
    },
  },
})
