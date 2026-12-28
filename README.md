# WakePage · 唤页

**English** · [简体中文](README.zh-CN.md) · [Download for Windows](https://github.com/yuniyouguan/wake-page/releases/latest)

**Open the web tools you built with AI, even after you restart your PC.**

![WakePage workspace](docs/assets/wakepage-workspace.png)

**Found this useful?** [Star WakePage on GitHub](https://github.com/yuniyouguan/wake-page) to help other AI builders find it and support continued maintenance.

## Why won't the page I bookmarked yesterday open?

I asked an AI assistant to build me a little web tool. It opened a tab, I tried it, and it worked so well that I bookmarked it.

The next morning at work, I clicked the bookmark. The browser couldn't connect.

I hadn't moved a file or changed a thing. I went back to the chat and asked, “Can you open that page you made for me yesterday?” A minute later, there it was. Then I restarted my PC and had to do it all over again.

**I knew how to use the tool. I just didn't know how to open it.**

After a few more projects, even finding the right chat took longer than using the tool. I wanted to click a link and get back to work.

If the address looked like `http://localhost:5173`, the page was probably running on your own computer. The bookmark saved the address. The program serving that address stopped when you shut down.

WakePage keeps your tools together in a Windows app. Add a finished page once, give it a name, and click its thumbnail whenever you need it. WakePage starts the local server, waits for it to be ready, and opens your default browser.

## Who it's for

- **You ask AI to build tools for everyday work.** Open your calculator or report viewer without finding the old chat or running a command.
- **You have several projects called `index.html`.** Recognize them by name and cover, group them by category, and keep favorites close.
- **You build static sites.** Save a built folder such as `dist` and reopen it later, or let your coding agent add it for you.

## Get started

Download and run the Windows x64 installer ending in `-setup.exe` from [GitHub](https://github.com/yuniyouguan/wake-page/releases/latest) or [Gitee](https://gitee.com/yuniyouguan/wake-page/releases). You can add a site yourself or ask your agent to do it. Both methods use the same library.

### Add a site yourself

Click **Add site** and choose what you have on disk.

| What you have | What to select |
| --- | --- |
| A single page with its styles, scripts, and images embedded | The file, such as `calculator.html` |
| An `index.html` alongside images, scripts, or stylesheets | The folder containing all those files |
| A frontend project with a build step | The finished output folder, such as `dist` |

Only have a preview link? Ask your assistant to save a standalone HTML file or build a static folder and tell you where it is. WakePage serves the finished files. A project that needs a backend still needs that backend running separately.

1. Review the entry file and the files WakePage will serve. Choose a name you'll recognize. Leave the port blank to let WakePage pick one.
2. Click **Add site**, then click its thumbnail. Your browser opens when the site is ready.
3. Next time, click the same thumbnail or press `Ctrl+K`, type the name, and press `Enter`. Opening a running site reuses its server.

### Use the WakePage Skill with an agent harness

If you use an agent harness such as Codex, install the skill once. The next time your agent finishes a page, ask it to add the site to WakePage and open it for you.

1. In the WakePage title bar, click **Install global skill**. Leave WakePage running. Closing the window keeps it in the system tray.
2. Fully quit and reopen your agent harness so it loads the skill. Start a new chat in your project folder.
3. Try the prompts below one at a time. On first use, the [skill](src-tauri/skills/wakepage/SKILL.md) guides the agent through connecting to WakePage's local MCP server. If the harness asks you to reconnect, do so and repeat the first prompt.

```text
$wakepage Check this folder and tell me the entry file and serving scope without starting the site.
$wakepage Add this static site as "Expense tracker" and open it.
$wakepage List my sites and tell me which ones are running.
```

Once **Expense tracker** appears in the workspace, you can open it directly, even after you close the chat.

The desktop app runs a Streamable HTTP MCP server at `http://127.0.0.1:17846/mcp`. The skill installer writes `~/.agents/skills/wakepage/SKILL.md` and leaves your agent configuration alone. The server accepts local connections without a token. Keep it on this computer. See [MCP setup and tools](docs/ai-integration.md#setup) (in Chinese).

## Make your bookmark work after a restart

1. Open your site from WakePage and bookmark **the address it opens**. It may differ from the original preview link.
2. Turn on **Settings → Start with Windows**. Leave the site running when you finish work.
3. The next time you sign in, WakePage starts in the tray and tries to restore the site on the same port. Once it's ready, open your bookmark.

Sites you stop stay stopped. You can always launch them from WakePage again. If you've saved data in the browser, keep the same port. Changing it can make the browser treat the site as a different origin.

## Manage your sites

- **Workspace** shows recent sites and favorites. Drag favorites to reorder them or focus a card and press `Alt + ←/→`.
- **My sites** lets you search by name or port, filter by status or category, and switch between grid and list views.
- **Site details** shows the local URL, serving scope, traffic, and logs. If you moved a folder or a port is busy, stop the site and change its path or port in **Settings**. Removing a site clears its library entry, cover, history, and statistics while leaving the original files on disk.
- **System tray** keeps sites and MCP running after you close the window. Right-click the tray icon and choose **Quit** to stop them.

**Choose files you trust.** A single-file site serves only the selected HTML file. A folder site makes regular files in that folder accessible by local URL, even if the page never links to them. Keep secrets, databases, and private documents outside that folder. Both the browser and the cover renderer run JavaScript.

## Development

WakePage uses Tauri 2, Rust, SeaORM, SQLite, Vue 3, TypeScript, and pnpm. From the repository root, run `pnpm install --frozen-lockfile` and then `pnpm tauri dev` to start the Windows app. Use `pnpm dev` for a browser preview of the interface, `pnpm check` to run checks, and `pnpm tauri build` to package the app.

[Architecture and local data](docs/architecture.md) · [Release guide](docs/release.md) · [Changelog](CHANGELOG.md)

## License

WakePage is available under the [MIT License](LICENSE).
