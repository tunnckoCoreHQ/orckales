# The site

The site at https://orckales.wgw.lol has a landing page and the product documents. Blume builds it from the folder `docs`, and Cloudflare serves the files as Workers Static Assets. The site has no Worker code.

The project of the site is the folder `site`. It has its own `package.json` and lockfile, and it is not a part of the cargo workspace.

## Content

The site publishes the folder [[docs]]. It has no copy of a document.

The config [[site/blume.config.ts]] sets `content.root` to `../docs` and `basePath` to `/docs`. A document at `docs/guide/install.md` is the page `/docs/guide/install`. See [[0007-the-site-and-the-binary-publish-one-docs-folder]] for the reason.

| Part of `docs` | On the site |
| --- | --- |
| `index.md` and `guide/` | The pages of the guide |
| `reference/` | One page for each reference document |
| `skills/` | Not pages. The option `agents.skills` publishes each skill under `/.well-known/agent-skills`, and the skill `orckales` as `/skill.md`. |

A skill has the frontmatter keys `name` and `description`, which Blume does not accept on a page. For that reason `content.exclude` leaves `skills/**` out of the pages.

The sidebar is the list `navigation.sidebar.items` in the config. A new page of the guide gets a line there.

### The landing page

The landing page at `/` is [[site/pages/index.astro]]. It uses the layout `PageLayout` of Blume for the head and the header, and it has a footer of its own.

The page is styled with the Tailwind v4 of Blume, which scans the `.astro` and `.tsx` files of `site`. It uses the shadcn components `Button` and `Card` from `site/components/ui`, in the style `base-nova` on Base UI. Astro renders them to HTML at build time. The page has no `client:*` directive, so it ships no React. Its one script is the copy button of the install command.

The footer of the landing page is fixed to the bottom of the screen, and the page has a bottom padding of the same height. The footer of the docs pages stays in the flow.

The page tints the tokens of Blume to the navy of the brand with the class `tide`. The docs pages keep the tokens of Blume.

To add a shadcn component, run `pnpm dlx shadcn@4.24.1 add <name>` in `site`. The file [[site/components.json]] holds the setup. The CLI needs each of its aliases to resolve, so the field `imports` of [[site/package.json]] maps `#components/*`, `#hooks/*`, and `#lib/*`. The CLI also refuses to run without [[site/tsconfig.json]], which sets the module resolution for those package imports. No build reads it.

### The theme

The file [[site/theme.css]] is the last layer of the styles of Blume.

- It caps the docs layout at `84rem` and centers it. The header and the footer get the padding that lines their content up with it.
- It gives the current sidebar link the accent color.
- It maps the color names of shadcn, such as `primary` and `card`, to the tokens of Blume.

### For agents

Blume writes a Markdown copy of each page, an `llms.txt`, and an `llms-full.txt`.

The text of `agents.llmsTxt.details` in the config opens `llms.txt`. It says when to use Orckales. Change it when the purpose or the install command of Orckales changes.

## Build

The site builds in two steps: Blume renders the pages, then Vite gives the pages to Cloudflare as static assets.

| Command, in `site` | What it does |
| --- | --- |
| `pnpm install` | Installs Blume, Vite, the Cloudflare plugin, `cf`, `lat-core`, and the packages of the shadcn components. |
| `pnpm dev` | Serves the site with reload. |
| `pnpm build` | Runs `blume build`, which writes the static site to `site/dist`. |
| `pnpm validate` | Runs `blume validate`, which fails on a link between pages that leads nowhere. |
| `pnpm lat` | Runs `lat-core check` on this vault. |
| `pnpm exec cf deploy --dry-run` | Runs the Vite build and shows what a deploy would upload. It sends nothing. |

The config [[site/vite.config.ts]] sets `publicDir` to `dist`. The plugin `@cloudflare/vite-plugin` then takes the pages of Blume as the static assets. The site has no Wrangler config. The file [[site/cloudflare.config.ts]] is the only config of the Worker.

The file [[site/.node-version]] pins Node, and the field `packageManager` of [[site/package.json]] pins pnpm. The tool `cf` does not run on Bun.

### The logo

The folder `site/public` holds two logos, `logo-eye.svg` and `logo-loop.svg`. One constant selects the logo of the site.

The constant `logo` at the top of [[site/blume.config.ts]] names the file. The config copies that file to `site/public/icon.svg`, because Blume takes the favicon from a file with that name. Git ignores the copy. The landing page shows the same file.

## Serving

The Worker `orckales-site` has static assets and no entrypoint. Cloudflare answers each request from the assets, and no code of the repository runs.

The settings in [[site/cloudflare.config.ts]]:

| Setting | Value | Why |
| --- | --- | --- |
| `name` | `orckales-site` | The name of the Worker. The API token of CI is scoped to it. |
| `domains` | `{ hostname: "orckales.wgw.lol", production: true, previews: true }` | The custom domain serves production, and its subdomains serve the previews. |
| `workersDev` | `false` | Production has one address. |
| `previewUrls` | `false` | A preview has no address on `workers.dev`. Its address is on the custom domain. |
| `assets.htmlHandling` | `drop-trailing-slash` | Blume links pages without a trailing slash. |
| `assets.notFoundHandling` | `404-page` | A path with no file gets the `404.html` of Blume, with the status 404. |

The file `_headers` that Blume writes to `dist` sets the content type of the Markdown and text files, and the `Link` header of `/`.

### Markdown for agents

A request with `Accept: text/markdown` gets the Markdown copy of the page. Transform Rules on the zone `wgw.lol` do this, outside this repository.

The rules live in the dashboard of Cloudflare and match `orckales.wgw.lol` and its preview hosts. The plan of the zone is Free, so the rules use no regex.

- A URL rewrite rule maps a request with `Accept: text/markdown` to the file `<path>.md`. It skips a path with a dot or a trailing slash.
- A URL rewrite rule maps `/` with `Accept: text/markdown` to `/index.md`.
- A response header rule adds `Vary: Accept` to a path with no dot, so a cache keeps the two forms apart.
- A response header rule sets `Content-Type: text/html; charset=utf-8` on a 404. The static assets answer a missing path with `404.html`, and the file `_headers` would type a missing `<path>.md` as Markdown.
- A response header rule sets `X-Robots-Tag: noindex` on the preview hosts.

Blume writes the copy of a page next to it, as `<path>.md`. A Markdown request for a path with no page gets the HTML of `404.html` with the status 404.

## Deploy

The domain itself changes only with a release. A merge to `master` goes to `nightly.orckales.wgw.lol`, and a pull request that changes what the site shows gets a preview of its own.

| Event | What runs |
| --- | --- |
| A pull request that changes what the site shows opens or gets a push | The workflow [[.depot/workflows/preview.yml]] waits for the checks of [[.depot/workflows/ci.yml]], then runs `cf previews deploy --prebuilt --preview-name pr-<number>`. The preview has the address `pr-<number>.orckales.wgw.lol`. The job writes that address, and the address of the deployment of the commit, in one comment on the pull request. |
| Such a pull request closes or merges | The same job runs `cf previews delete pr-<number>` and marks the comment as deleted. |
| A normal merge to `master` | The job `nightly site` of [[.depot/workflows/release.yml]] runs `cf previews deploy --prebuilt --preview-name nightly`. The nightly site is a preview that nothing deletes. |
| The merge of the release PR | The job `prod site` of the same workflow runs `cf deploy --prebuilt`, which puts the new version on `orckales.wgw.lol`. |

What the site shows comes from `docs`, `site`, the script [[.depot/version.sh]], and the action `build-site`. Any other pull request gets no preview and no comment about one, and neither does a release PR. The job `check` of [[.depot/workflows/ci.yml]] runs `pnpm lat`.

The action `build-site` runs `pnpm build`, adds `/version.json`, and runs `cf build`. The variable `CLOUDFLARE_PREVIEW_BUILD` is `true` for a preview and for nightly, because `cf previews deploy` refuses a production build. With `--prebuilt`, the step that deploys uploads that output and builds nothing.

A preview upload uses the domains that exist on the Worker and does not apply the domains of the config. Only `cf deploy` applies them. The setting `previews: true` makes Cloudflare create the wildcard DNS record and certificate `*.orckales.wgw.lol`.

Cloudflare does not add `X-Robots-Tag: noindex` to a preview on a custom domain, so a Transform Rule adds it. Each page of a preview also has the canonical URL of its page in production, because `deployment.site` in the Blume config is `https://orckales.wgw.lol`.

A pull request that closes before its checks passed has no preview. The delete then gets the error 10025, `Preview not found`, and the job passes.

The job of the preview waits in its first step, because `needs` cannot name a job of another workflow. The step reads the check runs of the commit until each check in its list passed, and it fails when one did not. A new job of [[.depot/workflows/ci.yml]] joins that list.

The delete checks out the default branch, because the branch of a closed pull request can be gone. A push and a close stop the run before them, so an older run cannot deploy the preview again after the delete.

The site jobs have two caches. The first is the pnpm store, keyed on `site/pnpm-lock.yaml`. The second is the render cache of Blume, in `site/.blume/.cache` and `site/node_modules/.cache/blume`. Its key is a hash of `docs`, the config, the pages, and `site/public`.

### version.json

Every deploy serves the static file `/version.json`, which names the commit that it shows. The script [[.depot/version.sh]] writes it into `dist` after `pnpm build`, with the header `Cache-Control: no-store`.

| Field | Value |
| --- | --- |
| `commit` | The full SHA. In a preview it is the head of the pull request, not the merge commit that CI checks out. |
| `source` | The tree of that commit on GitHub. |
| `channel` | `preview`, `nightly`, or `prod`. |
| `version` | The version that the push publishes. It is `null` in a preview, and on a nightly that publishes none. |
| `pr` | The number of the pull request in a preview, else `null`. |
| `built_at` | The time of the build, in UTC. |

After each deploy, the job reads the file from the public address for up to a minute. It fails when the file does not name the commit that it deployed. A local `pnpm build` writes no such file.

### Secrets

The jobs read two Depot CI secrets of the repository, `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`. Only the step that deploys or deletes has them in its `env`. The install, the build, and every other step do not.

The token is an account-owned API token with two permissions: `Individual Workers Editor` on the Worker `orckales-site`, and `Workers Routes Write` on the zone `wgw.lol`. It cannot create a Worker and it cannot change another Worker. A pull request from a fork gets no secret, so its job builds the site and skips the deploy, and the cleanup skips it.

A token for one Worker needs that Worker to exist. To move the site to a Worker with another name, deploy once with a login that can create a Worker, then make a new token for it.
