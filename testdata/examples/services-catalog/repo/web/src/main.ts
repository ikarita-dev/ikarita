// The start of the shop website.
import { loadStripe } from "@stripe/stripe-js";
import { pay } from "./pay";
import { track } from "./track";
import { notify } from "./mail";

const stripe = await loadStripe(import.meta.env.VITE_STRIPE_PUBLISHABLE_KEY);
track("open");
await pay(stripe, 100);
await notify("paid");
