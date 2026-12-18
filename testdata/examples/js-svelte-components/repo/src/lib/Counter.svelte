<script context="module" lang="ts">
  // A button that counts the clicks of the person.

  export const start = 0;
</script>

<script lang="ts">
  let count = $state(start);
  let a = 1;
  let b = 2;
</script>

<button onclick={() => count++}>{count}</button>
{#if a<b}<p>x</p>{/if}
