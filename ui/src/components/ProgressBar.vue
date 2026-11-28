<script setup lang="ts">
// A progress bar. With `unknown`, it shows activity instead of an amount.
// `danger`: red fill, for a queue where every link failed.
// `label`: what screen readers announce for the bar.
defineProps<{ value: number; unknown?: boolean; thin?: boolean; danger?: boolean; label?: string }>();
</script>

<template>
  <div
    class="bar"
    :class="{ thin, unknown, danger }"
    role="progressbar"
    :aria-label="label"
    :aria-valuenow="unknown ? undefined : Math.round(value * 100)"
    aria-valuemin="0"
    aria-valuemax="100"
  >
    <div
      class="fill"
      :style="unknown ? undefined : { transform: `translateX(${Math.round(value * 1000) / 10 - 100}%)` }"
    />
  </div>
</template>

<style scoped>
.bar {
  position: relative;
  height: 6px;
  border-radius: 999px;
  background: var(--surface-3);
  overflow: hidden;
}
.bar.thin {
  height: 4px;
}
/* Moved with transform rather than resized, so it doesn't redo layout. */
.fill {
  width: 100%;
  height: 100%;
  border-radius: inherit;
  background: var(--accent-solid);
  transition: transform 0.3s linear;
}
.danger .fill {
  background: var(--danger-solid);
}
.unknown .fill {
  width: 35%;
  transition: none;
  animation: slide 1.4s ease-in-out infinite;
}
/* Percentages are of the fill's own width: 286% takes it past the end. */
@keyframes slide {
  from {
    transform: translateX(-100%);
  }
  to {
    transform: translateX(286%);
  }
}
</style>
