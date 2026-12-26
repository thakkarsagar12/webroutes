import { provideRouter } from '@angular/router';

const version = 2;

provideRouter([
  { path: buildPath(), component: BuiltComponent, children: [{ path: 'x', component: XComponent }] },
  {
    path: 'shop',
    component: ShopComponent,
    children: [{ path: `v${version}`, component: VersionComponent }],
  },
]);
