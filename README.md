# WakePage · 唤页

**English** · [简体中文](README.zh-CN.md)

WakePage is a Windows launcher for local HTML files and static sites. Add a page you built with AI or a folder you exported from a web project. Click its thumbnail whenever you need it. WakePage starts a local server, waits until the site is ready, and opens it in your default browser.

Your library, fixed ports, and favorite order survive a restart. You can also [use an AI assistant](#use-wakepage-with-an-ai-assistant) to check, add, and launch sites through MCP.

## Install and update

Download the Windows x64 installer ending in `-setup.exe` from [GitHub Releases](https://github.com/yuniyouguan/wake-page/releases/latest) or [Gitee Releases](https://gitee.com/yuniyouguan/wake-page/releases). See the [changelog](CHANGELOG.md) for release notes.

**Upgrading from 0.1.0?** Install 0.1.1 or later manually once to enable in-app updates.

Starting with 0.1.1, WakePage checks for updates in the background at startup. A red dot appears on the update icon in the title bar when a new version is available. Click it to read the release notes. The download starts only when you choose **Update and restart**. Hosting pauses briefly during installation. WakePage then tries to restore the sites that were running.

For manual checks only, turn off **Check for updates at startup** in **Settings**. You can still use the update icon at any time.

## Open your first site

1. Click **Add site**. Choose a single `.html` file if it contains all its styles, scripts, and images. If the page uses separate files, choose the folder containing `index.html`. You can also paste an absolute path and click **Check site**.
2. Review the entry file and scope. Set a name, category, and port, or leave the port blank for automatic assignment. Click **Add site** to save the entry locally. Adding the same entry again keeps its existing settings.
3. Click the thumbnail to launch the site and open it in your browser. To run it without opening a tab, choose **Start only** from **More actions**. Opening a running site reuses its server. WakePage captures a cover on the first successful launch. You can refresh it in **Site details**.
4. If the port is busy, free it or choose another under **Site details → Settings** and retry. If you move the site, update its path there. You can change the name and category while the site runs. Stop it before changing its path or port.

**Choose a folder that contains only files you want to serve locally.** Single-file mode serves just the selected HTML file. Folder mode makes regular files in that folder accessible by URL, including files the page never links to. Keep keys, databases, and personal documents outside it. The server listens only on the local loopback interface. Both the browser and the cover renderer run JavaScript, so add only content you trust.

## Everyday use

- **Workspace** shows recently used sites, new additions, and favorites. Check uptime, open a site, or stop it. Drag favorites to reorder them or focus a card and press `Alt + ←/→`. A site counts as recently used once Windows accepts the request to open it.
- **My sites** lets you search, filter by status or category, sort, and page through a grid or list. Choose **Manage categories** in the category menu to adjust names, icons, colors, and order. Deleting a category moves its sites to **Uncategorized**.
- **Site details** shows the serving scope, settings, traffic, and logs. Removing a site stops its server and clears the library entry, cover, run history, and statistics. Your original files stay on disk.
- **Search** opens with `Ctrl+K`. Type a name or port, then press `Enter` to open the first result.
- **Settings** opens from the gear in the title bar. Choose a language, follow the system theme, manage startup, or view app logs. You can also switch between light and dark mode in the title bar.
- **System tray** keeps sites and MCP running when you close the window or press `Alt+F4`. Click the tray icon to show or hide WakePage. Right-click to search, add a site, or quit. **Quit** stops all managed sites and the MCP server.

### Start with Windows

Turn on **Start with Windows** in **Settings**, then launch the sites you want to keep available. At the next Windows sign-in, WakePage starts in the tray and tries to restore the sites that were running at the last exit, using their previous ports. It opens neither the main window nor a browser tab. Sites you stopped stay stopped. When you start WakePage manually, it shows the window and launches sites on demand.

Sites remain local to this computer. If one fails to start, the others can still come back. Open WakePage from the tray, check the site's logs, fix its path or port, and retry. The startup entry points to the current executable, so enable it from an installed copy in a stable location.

Browser storage is tied to the site's origin. If saved data seems to disappear after a port change, switch back to the previous port and try again.

## Traffic and logs

Click **Visitors today** or **Pageviews today** in the workspace to see trends over 7 or 30 days for one site or the whole library. Pageviews count successful HTML document requests and exclude readiness checks, automatic cover captures, and subresources such as images. WakePage estimates visitors per site and local calendar day using a browser identifier. Similar identifiers may count as one visitor. Totals add up the per-site counts, so a visitor to two sites can count twice.

Under **Site details → Logs**, review launches, readiness, failures, and stops. Filter by run or level, search, pause live scrolling, export the filtered results, or clear completed runs. **Settings → App logs** covers WakePage startup, storage, and background services.

See [Architecture and local data](docs/architecture.md) (in Chinese) for data locations, log retention, and upgrade recovery.

## Use WakePage with an AI assistant

Click **Install global skill** or **Update skill** in the title bar. Leave WakePage running, then **fully quit and reopen your AI app**. Start a new chat in your project directory and try one of these prompts.

```text
$wakepage Check the static site in this folder.
$wakepage Add this static site to WakePage and open it.
$wakepage List my sites and tell me which ones are running.
```

The desktop app runs a local Streamable HTTP MCP server at `http://127.0.0.1:17846/mcp`. It requires no token. The skill guides the agent through connecting to the server. See [MCP tools and usage](docs/ai-integration.md) (in Chinese).

## Development

WakePage uses Tauri 2, Rust, SeaORM, SQLite, Vue 3, TypeScript, and pnpm. Run these commands from the repository root.

| Command | Purpose |
| --- | --- |
| `pnpm install --frozen-lockfile` | Install frontend dependencies from the lockfile. |
| `pnpm tauri dev` | Start the Windows desktop app and frontend dev server. |
| `pnpm dev` | Preview [Workspace](http://localhost:1420/#/), [My sites](http://localhost:1420/#/sites), and [Settings](http://localhost:1420/#/settings) in a browser. Native features require the desktop app. |
| `pnpm check` | Run frontend tests, type checks, and a build, then Rust formatting checks, Clippy, and tests. |
| `pnpm tauri build` | Build the desktop installer. |
| `pnpm build:release` | Prepare a signed Windows update and both manifests locally. See the [release guide](docs/release.md) (in Chinese). |

WakePage currently serves static HTML and built frontend folders such as `dist`. Running Vite from source, managing backend processes, creating desktop shortcuts, opening sites in standalone windows, and sharing sites over a LAN are planned for later releases.

## License

WakePage is available under the [MIT License](LICENSE).
