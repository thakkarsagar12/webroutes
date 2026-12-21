import { Routes } from '@angular/router';
import { cartGuard } from './cart.guard';

const base: Routes = [{ path: 'list', loadComponent: () => import('./list.component').then((m) => m.ListComponent) }];

export const SHOP_ROUTES: Routes = [
  ...base,
  { path: 'cart', canMatch: [cartGuard], loadComponent: () => import('./cart.component').then((m) => m.CartComponent) },
];
