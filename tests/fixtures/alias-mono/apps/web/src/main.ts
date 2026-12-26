import { provideRouter } from '@angular/router';
import { shared } from '@libs/shared.routes';

provideRouter([
  ...shared,
  { path: 'admin', loadChildren: () => import('@libs/admin/admin.routes').then((m) => m.admin) },
]);
