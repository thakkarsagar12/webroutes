# webroutes

List every route of an Angular app from its source code.

For each page you get the URL path, whether it is eager, lazy or a redirect,
the component it opens, the guards that protect it, and the file and line
where the route is written.

It reads the code. It does not run the app or need a browser.

## Use

```sh
cargo install --path .
webroutes path/to/angular-app                 # table
webroutes path/to/angular-app --format csv    # open in a spreadsheet
webroutes path/to/angular-app --format json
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

`webroutes mcp` runs an MCP server on stdio with one tool, `list_routes`.
It takes `project_dir` (absolute path) and returns the route table as JSON.

Claude Code:

```sh
claude mcp add webroutes -- /absolute/path/to/webroutes mcp
```

Any other MCP client: run the command `webroutes` with the argument `mcp`.

## What it understands

- Root tables in `provideRouter(...)` and `RouterModule.forRoot(...)`.
- `children`, `loadChildren` and `loadComponent`.
- Route arrays imported from other files, spread with `...`, or changed with
  `.map((r) => ({ ...r, canActivate: [guard] }))`.
- `RouterModule.forChild(...)` inside a lazy module.
- Guards in `canActivate`, `canMatch`, `canActivateChild` and `canLoad`.
  Guards on a parent are added to every child.

## Not yet

- Import paths from `tsconfig` `paths` aliases. Only relative imports work.
- Routes built at run time, for example from an API response.

## License

MIT or Apache-2.0, at your choice.
