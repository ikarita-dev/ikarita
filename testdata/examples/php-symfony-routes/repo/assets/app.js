// Starts the pages of the library.
import { lend } from 'loans';
import { loadStripe } from '@stripe/stripe-js';

lend(1);
loadStripe('pk');
