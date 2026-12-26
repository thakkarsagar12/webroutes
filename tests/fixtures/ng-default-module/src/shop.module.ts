import { NgModule } from '@angular/core';
import { RouterModule } from '@angular/router';

@NgModule({ imports: [RouterModule.forChild([{ path: 'cart', component: CartComponent }])] })
export default class ShopModule {}
