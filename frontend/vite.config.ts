import { spawn } from "node:child_process";
import { connect } from "node:net";

import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";

// Until the Rust API runs, `npm run dev` starts the json-server mock API (mock-api/) and proxies
// /api to it. `npm run dev:api` proxies to the Rust API on :8080 instead.
const useMock = process.env.MOCK_API !== "off";
const MOCK_PORT = 3001;

/** The mock server's process group; kept across config reloads so a restart stops the old one. */
const registry = globalThis as { mockApiPid?: number };

function stopMock() {
  const pid = registry.mockApiPid;
  registry.mockApiPid = undefined;
  if (pid === undefined) return;
  try {
    process.kill(-pid, "SIGTERM"); // the whole group: tsx watch and the server it runs
  } catch {
    // already gone
  }
}

/** True when something already listens on the mock port (another dev server started it). */
const portBusy = (port: number) =>
  new Promise<boolean>((resolve) => {
    const socket = connect(port, "localhost");
    socket.once("connect", () => (socket.destroy(), resolve(true)));
    socket.once("error", () => resolve(false));
  });

/** Starts mock-api/server.ts with the dev server and stops it on exit. Removed with mock-api/. */
function mockApi(): Plugin {
  return {
    name: "mock-api",
    apply: "serve",
    async configureServer(server) {
      if (!useMock) return;
      stopMock();
      if (await portBusy(MOCK_PORT)) {
        server.config.logger.info(`Mock API already running on :${MOCK_PORT}; using it.`);
        return;
      }
      const child = spawn(
        "node_modules/.bin/tsx",
        ["watch", "--tsconfig", "tsconfig.mock.json", "mock-api/server.ts"],
        {
          stdio: "inherit",
          detached: true,
          env: { ...process.env, MOCK_API_PORT: String(MOCK_PORT) },
        },
      );
      registry.mockApiPid = child.pid;
      server.httpServer?.on("close", stopMock);
      process.once("exit", stopMock);
    },
  };
}

export default defineConfig({
  plugins: [react(), tailwindcss(), mockApi()],
  resolve: {
    alias: [{ find: /^@\//, replacement: "/src/" }],
  },
  server: {
    port: 5173,
    proxy: {
      "/api": useMock ? `http://localhost:${MOCK_PORT}` : "http://localhost:8080",
    },
  },
});
