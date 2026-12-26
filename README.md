# webroutes

List every route of a web app from its source code.

For each page you get the URL path, whether it is eager, lazy or a redirect,
the component it opens, the guards that protect it, and the file and line
where the route is written.

It reads the code. It does not run the app or need a browser.

## Use

```sh
npx webroutes path/to/app                     # no install needed
npm install -g webroutes                      # or install it
cargo install webroutes                       # or build from source
```

```sh
webroutes path/to/app                 # table
webroutes path/to/app --format csv    # open in a spreadsheet
webroutes path/to/app --format json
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

Warnings go to stderr, one line for each place where routes may be missing:
a file that cannot be read, or code that the tool cannot follow.

## Use from an AI agent (MCP)

`webroutes mcp` runs an MCP server on stdio with one tool, `list_routes`.
It works for every framework above.
It takes `project_dir` (absolute path) and returns the route table as JSON.
Warnings, if any, come as a second text block.

Claude Code:

```sh
claude mcp add webroutes -- npx -y webroutes mcp
```

Any other MCP client: run the command `webroutes` with the argument `mcp`.

## Frameworks

| Framework | How routes are found | Guards column shows |
|---|---|---|
| Angular | `provideRouter` / `forRoot` tables in code | `canActivate`, `canMatch`, `canActivateChild`, `canLoad` |
| Vue Router | `createRouter({ routes })` in code | `beforeEnter` |
| React Router | `createBrowserRouter` / `createHashRouter` tables and `<Routes>` in code | always empty, see below |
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

Planned: Remix, SolidStart, TanStack Router.

## Code table details

- Root tables in `provideRouter(...)` and `RouterModule.forRoot(...)`.
- `children`, `loadChildren` and `loadComponent`.
- Route arrays imported from other files, spread with `...`, or changed with
  `.map((r) => ({ ...r, canActivate: [guard] }))`.
- `RouterModule.forChild(...)` inside a lazy module.
- Lazy files with a default export: `loadChildren: () => import('./x.routes')`.
- Vue pages made with `defineAsyncComponent(...)` are `lazy`.
- React Router: `element`, `Component`, `lazy`, `React.lazy`, `index`,
  `<Navigate>`, `loader: () => redirect(...)` and
  `createRoutesFromElements(...)`. React has no guard setting, so check
  wrapper components and loaders yourself.
- Paths from constants, for example `path: paths.admin.path`.
- Import aliases from `tsconfig.json`: `paths`, `baseUrl`, `extends` and
  `references`.
- A `?` in a path means that part is only known when the app runs, for
  example a translated path, an Angular `matcher`, or a spread that can hold
  the path (`{ ...page, element: <Page /> }`).
- A `.js` file with the same route table as a `.ts` file is a compiled copy.
  It is not listed, and you get a warning.
- Guards in `canActivate`, `canMatch`, `canActivateChild`, `canLoad` and
  Vue's `beforeEnter`, also inside `x || [guard]` and `c ? [a] : [b]`.
  Guards on a parent are added to every child.

## Not yet

- Routes built at run time, for example from an API response, or with
  `list.map(toRoute)`. These routes are missing from the output.
- `useRoutes(...)`, `cond && [...]` and `export ... from` files. You get a
  warning, and these routes are missing from the output.
- A function parameter with the same name as a constant: the constant is used.
- A React `<Routes>` inside a page is listed from `/`, not from the path of
  that page.
- React Router framework mode (`routes.ts`).
- `extends` of a tsconfig from an npm package.
- Next.js redirects in `next.config`, Nuxt per-page `definePageMeta`
  middleware, and Next.js regex matchers (only their literal prefix is used).

## License

MIT or Apache-2.0, at your choice.
