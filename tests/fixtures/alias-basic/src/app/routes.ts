import { wild } from '@app/wild.routes';
import { based } from 'app/based.routes';

export const routes = [
  ...wild,
  ...based,
  { path: 'lazy', loadChildren: () => import('@app/lazy.routes').then((m) => m.lazy) },
];
