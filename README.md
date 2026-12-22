# web-routes

List every route of a web app from its source code.

For each page you get the URL path, whether it is eager, lazy or a redirect,
the component it opens, the guards that protect it, and the file and line
where the route is written.

It reads the code. It does not run the app or need a browser.

## Use

```sh
npx web-routes path/to/app                     # no install needed
npm install -g web-routes                      # or install it
cargo install web-routes                       # or build from source
```

```sh
web-routes path/to/app                 # table
web-routes path/to/app --format csv    # open in a spreadsheet
web-routes path/to/app --format json
```

Example output:

```
path | kind | target | guards | source
/ | eager | HomeComponent |  | src/app/app.routes.ts:8
/login | lazy | LoginComponent |  | src/app/app.routes.ts:9
/admin/users | eager | UsersComponent | authGuard | src/app/admin/admin.routes.ts:5
/shop/cart | lazy | CartComponent | cartGuard | src/app/shop/shop.routes.ts:8
/old-login | redirect | login |  | src/app/app.routes.ts:13
```

A page with an empty `guards` column has no guard. Check that this is what
you want.

## Use from an AI agent (MCP)

`web-routes mcp` runs an MCP server on stdio with one tool, `list_routes`.
It works for every framework above.
It takes `project_dir` (absolute path) and returns the route table as JSON.

Claude Code:

```sh
claude mcp add web-routes -- npx -y web-routes mcp
```

Any other MCP client: run the command `web-routes` with the argument `mcp`.

## Frameworks

| Framework | How routes are found | Guards column shows |
|---|---|---|
| Angular | `provideRouter` / `forRoot` tables in code | `canActivate`, `canMatch`, `canActivateChild`, `canLoad` |
| Vue Router | `createRouter({ routes })` in code | `beforeEnter` |
| Next.js | `app/` (`page`, `route`) and `pages/` folders | `middleware` when its `matcher` covers the path |
| Nuxt | `pages/`, `server/api`, `server/routes` folders | names of `middleware/*.global.ts` |
| SvelteKit | `src/routes` (`+page.svelte`, `+server.ts`) | `hooks.server` when the file exists |
| Astro | `src/pages` pages and endpoints | `middleware` when the file exists |

The framework is found from `package.json`. Folder-based frameworks win over
code tables.

Kinds: `eager` and `lazy` (code tables), `page` and `api` (folder routing),
`redirect`.

For folder-based frameworks the guards column means "matched", not
"secured". The tool sees that a middleware runs for the path. It does not
prove the middleware blocks anyone.

Planned: React Router (data and JSX routes), Remix, SolidStart, TanStack
Router.

## Angular and Vue details

- Root tables in `provideRouter(...)` and `RouterModule.forRoot(...)`.
- `children`, `loadChildren` and `loadComponent`.
- Route arrays imported from other files, spread with `...`, or changed with
  `.map((r) => ({ ...r, canActivate: [guard] }))`.
- `RouterModule.forChild(...)` inside a lazy module.
- Guards in `canActivate`, `canMatch`, `canActivateChild`, `canLoad` and
  Vue's `beforeEnter`, also inside `x || [guard]` and `c ? [a] : [b]`.
  Guards on a parent are added to every child.

## Not yet

- Import paths from `tsconfig` `paths` aliases. Only relative imports work.
- Routes built at run time, for example from an API response.
- Next.js redirects in `next.config`, Nuxt per-page `definePageMeta`
  middleware, and Next.js regex matchers (only their literal prefix is used).

## License

MIT or Apache-2.0, at your choice.
