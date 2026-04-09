import index from "./index.html";

const PORT = 1420;

const server = Bun.serve({
  port: PORT,
  hostname: "localhost",

  routes: {
    "/": index,
  },

  // Fallback: serve the SPA shell for any unmatched route
  fetch(req) {
    return new Response(Bun.file("./index.html"), {
      headers: { "Content-Type": "text/html" },
    });
  },

  development: {
    hmr: true,
    console: true,
  },
});

console.log(`[Frontend] Server running on http://localhost:${PORT}`);
