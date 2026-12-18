<script setup lang="ts">
// One order: its lines and its total.

import { useRoute } from "#imports";
import OrderLines from "~/components/OrderLines.vue";

const route = useRoute();
</script>

<template>
  <OrderLines :id="route.params.id" />
</template>
