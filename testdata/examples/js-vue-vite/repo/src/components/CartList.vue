<script setup lang="ts">
// The list of the items in the cart, with their prices.

import Badge from "./Badge.vue";

defineProps<{ items: { name: string; price: number }[] }>();
</script>

<template>
  <ul>
    <li v-for="item in items" :key="item.name">{{ item.name }} <Badge /></li>
  </ul>
</template>
