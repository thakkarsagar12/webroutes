import { Routes } from '@angular/router';
import { UsersComponent } from './users.component';

export const adminRoutes: Routes = [
  { path: 'users', component: UsersComponent },
  { path: 'users/:id', loadComponent: () => import('./user-detail.component').then((m) => m.UserDetailComponent) },
];
