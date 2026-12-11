import { defineConfig } from "vitepress";

export default defineConfig({
  title: "Lock In",
  description: "Study smarter, sleep enough. Developer docs.",
  base: process.env.DOCS_BASE ?? "/",
  cleanUrls: true,
  ignoreDeadLinks: ["localhostLinks"],
  lastUpdated: true,
  themeConfig: {
    nav: [
      { text: "Product", link: "/product/vision" },
      { text: "Engine", link: "/engine/science" },
      { text: "Privacy", link: "/privacy/architecture" },
      { text: "Workflow", link: "/workflow/vibe-coding" },
      { text: "ADRs", link: "/adr/" },
    ],
    sidebar: [
      {
        text: "Product",
        items: [
          { text: "Vision & audience", link: "/product/vision" },
          { text: "Roadmap", link: "/product/roadmap" },
          { text: "Critter", link: "/product/critter" },
        ],
      },
      {
        text: "Architecture",
        items: [{ text: "Overview", link: "/architecture/overview" }],
      },
      {
        text: "Engine",
        items: [
          { text: "The science", link: "/engine/science" },
          { text: "Focus score", link: "/engine/focus-score" },
          { text: "Study modes & planner", link: "/engine/goals" },
        ],
      },
      {
        text: "Privacy",
        items: [
          { text: "Architecture", link: "/privacy/architecture" },
          { text: "Data inventory", link: "/privacy/data-inventory" },
          { text: "Threat model", link: "/privacy/threat-model" },
        ],
      },
      {
        text: "Workflow",
        items: [
          { text: "Vibe-coding with agents", link: "/workflow/vibe-coding" },
          { text: "Claude Code tooling", link: "/workflow/claude-tooling" },
          { text: "Dev setup", link: "/workflow/setup" },
          { text: "CI/CD & releases", link: "/workflow/release" },
        ],
      },
      {
        text: "Decisions",
        items: [
          { text: "ADR index", link: "/adr/" },
          { text: "0001 Tauri + Rust stack", link: "/adr/0001-tauri-rust-stack" },
          { text: "0002 Local-only data", link: "/adr/0002-local-only-data" },
          { text: "0003 University students", link: "/adr/0003-student-audience" },
          { text: "0004 Input counts + settings", link: "/adr/0004-input-counts-and-settings" },
        ],
      },
    ],
    search: { provider: "local" },
  },
});
