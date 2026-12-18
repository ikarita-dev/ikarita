<svelte:head><script>window.x = 1;</script></svelte:head>
<script lang="ts">
  // The start page: the list of items.
  import Counter from "$lib/Counter.svelte";

  fetch("/api/items");
</script>
<Counter />
