import { RouterModule } from '@angular/router';

RouterModule.forRoot([
  { path: 'admin', loadChildren: () => import('./admin.module') },
  { path: 'shop', loadChildren: () => import('./shop.module').then((m) => m.default) },
]);
