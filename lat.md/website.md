# The site

The site at https://orckales.wgw.lol has a landing page and the product documents. Blume builds it from the folder `docs`, and a Cloudflare Worker serves it.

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

The landing page at `/` is [[site/pages/index.astro]]. It uses the layout of Blume for the header and the footer, and its own styles for the rest.

### For agents

Blume writes a Markdown copy of each page, an `llms.txt`, and an `llms-full.txt`.

The text of `agents.llmsTxt.details` in the config opens `llms.txt`. It says when to use Orckales. Change it when the purpose or the install command of Orckales changes.

## Build

The site builds in two steps: Blume renders the pages, then Vite packs the Worker with the pages as its assets.

| Command, in `site` | What it does |
| --- | --- |
| `pnpm install` | Installs Blume, Vite, the Cloudflare plugin, `cf`, and `lat-core`. |
| `pnpm dev` | Serves the site with reload. |
| `pnpm build` | Runs `blume build`, which writes the static site to `site/dist`. |
| `pnpm validate` | Runs `blume validate`, which fails on a link between pages that leads nowhere. |
| `pnpm lat` | Runs `lat-core check` on this vault. |
| `pnpm exec cf deploy --dry-run` | Runs the Vite build and shows what a deploy would upload. It sends nothing. |

The config [[site/vite.config.ts]] sets `publicDir` to `dist`. The plugin `@cloudflare/vite-plugin` then takes the pages of Blume as the static assets of the Worker. The site has no Wrangler config. The file [[site/cloudflare.config.ts]] is the only config of the Worker.

The file [[site/.node-version]] pins Node, and the field `packageManager` of [[site/package.json]] pins pnpm. The tool `cf` does not run on Bun.

### The logo

The folder `site/public` holds two logos, `logo-eye.svg` and `logo-loop.svg`. One constant selects the logo of the site.

The constant `logo` at the top of [[site/blume.config.ts]] names the file. The config copies that file to `site/public/icon.svg`, because Blume takes the favicon from a file with that name. Git ignores the copy. The landing page shows the same file.

## The Worker

The Worker [[site/src/index.ts]] gives each request to the static assets. It adds one behavior: a request with `Accept: text/markdown` gets the Markdown copy of the page.

Blume writes the copy of a page next to it, as `<path>.md`. The Worker maps the path of the request to that file. A page that does not exist gets `/404.md` with the status 404. Each page response has the header `Vary: Accept`, so a cache keeps the two forms apart.

The settings in [[site/cloudflare.config.ts]]:

| Setting | Value | Why |
| --- | --- | --- |
| `name` | `orckales-site` | The name of the Worker. The API token of CI is scoped to it. |
| `domains` | `orckales.wgw.lol` | The custom domain of production. |
| `workersDev` | `false` | Production has one address. |
| `previewUrls` | `true` | A preview needs an address on `workers.dev`. |
| `assets.htmlHandling` | `drop-trailing-slash` | Blume links pages without a trailing slash. |
| `assets.notFoundHandling` | `404-page` | A path with no file gets the `404.html` of Blume. |
| `assets.runWorkerFirst` | `true` | Each request goes through the Worker, so it can answer with Markdown. |

## Deploy

The job `site` of [[.depot/workflows/ci.yml]] deploys the site. No release of the crates starts it.

| Event | What the job does |
| --- | --- |
| A pull request | It runs `cf previews deploy --preview-name pr-<number>`. The preview has the address `pr-<number>-orckales-site.<account subdomain>.workers.dev`, and Cloudflare tells search engines not to index it. |
| A push to `master` | It runs `cf deploy`, which puts the new version on `orckales.wgw.lol`. |

Before a deploy, the job runs `pnpm lat` and `pnpm build`. Both commands of `cf` run the Vite build themselves.

The job has two caches. The first is the pnpm store, keyed on `site/pnpm-lock.yaml`. The second is the render cache of Blume, in `site/.blume/.cache` and `site/node_modules/.cache/blume`. Its key is a hash of `docs`, the config, the pages, and `site/public`.

### Secrets

The job reads two Depot CI secrets of the repository, `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.

The token is an account-owned API token with two permissions: `Individual Workers Editor` on the Worker `orckales-site`, and `Workers Routes Write` on the zone `wgw.lol`. It cannot create a Worker and it cannot change another Worker. A pull request from a fork gets no secret, so its job builds the site and skips the deploy.

A token for one Worker needs that Worker to exist. To move the site to a Worker with another name, deploy once with a login that can create a Worker, then make a new token for it.
