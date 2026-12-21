import { NgModule } from '@angular/core';
import { RouterModule } from '@angular/router';
import { InvoicesComponent } from './invoices.component';
import { adminOnly } from './admin.guard';

@NgModule({
  imports: [RouterModule.forChild([{ path: 'invoices', component: InvoicesComponent, canActivate: [adminOnly] }])],
})
export class BillingModule {}
