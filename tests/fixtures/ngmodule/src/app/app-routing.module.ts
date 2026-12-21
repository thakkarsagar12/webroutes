import { NgModule } from '@angular/core';
import { RouterModule, Routes } from '@angular/router';
import { HomeComponent } from './home.component';
import { adminOnly } from './billing/admin.guard';
import { betaGuard, stableGuard } from './flags';

const beta = true;

const routes: Routes = [
  { path: '', component: HomeComponent },
  { path: 'labs', canActivate: beta ? [betaGuard] : [stableGuard], component: HomeComponent },
  { path: 'billing', canActivate: [adminOnly], loadChildren: () => import('./billing/billing.module').then((m) => m.BillingModule) },
];

@NgModule({ imports: [RouterModule.forRoot(routes)], exports: [RouterModule] })
export class AppRoutingModule {}
