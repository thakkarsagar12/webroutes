import { Routes } from '@angular/router';
import { authGuard } from './auth.guard';
import { adminRoutes } from './admin/admin.routes';
import { reportRoutes as reports } from './reports/report.routes';
import { HomeComponent } from './home.component';

export const routes: Routes = [
  { path: '', component: HomeComponent },
  { path: 'login', loadComponent: () => import('./login.component').then((m) => m.LoginComponent) },
  { path: 'admin', canActivate: [authGuard], children: adminRoutes },
  { path: 'shop', loadChildren: () => import('./shop/shop.routes').then((m) => m.SHOP_ROUTES) },
  { path: 'reports', children: reports.map((r) => ({ ...r, canActivate: r.canActivate || [authGuard] })) },
  { path: 'old-login', redirectTo: 'login' },
  { path: '**', redirectTo: '' },
];
