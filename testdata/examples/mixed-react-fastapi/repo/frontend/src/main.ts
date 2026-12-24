/** @file Starts the page of the market. */
import { showStalls } from "./stalls";
import { addToCart } from "./cart";

showStalls().then(() => addToCart(1, 2));
