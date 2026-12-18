<template>
  <main class="home">
    <TopBar />
    <template v-if="items.length">
      <h1>Your cart</h1>
      <CartList :items="items" />
    </template>
    <template v-else>
      <h1>Your cart is empty</h1>
      <p>Add an item to see it here.</p>
    </template>
    <footer>
      <p>Prices include tax.</p>
      <p>
        Free delivery from 30 euros.
      </p>
    </footer>
    <aside>
      <p>Need help? Write to us.</p>
    </aside>
  </main>
</template>

<script>
export default { name: "HomeView" };
</script>

<script setup lang="ts">
// The home screen: the cart of the person, or a note when it is empty.

import CartList from "../components/CartList.vue";
import { loadCart } from "@/api/cart";

const items = await loadCart();
</script>

<style scoped>
.home > h1 { margin: 0; }
</style>
