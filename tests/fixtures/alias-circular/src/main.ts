import { provideRouter } from '@angular/router';
import { a } from './a.routes';
import { b } from 'not-an-alias';

provideRouter([...a, ...b]);
