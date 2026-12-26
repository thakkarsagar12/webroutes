import { provideRouter } from '@angular/router';

provideRouter([
  { path: 'named', loadChildren: () => import('./named.routes') },
  { path: 'inline', loadChildren: () => import('./inline.routes') },
]);
