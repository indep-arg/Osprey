<script setup lang="ts">
// The whole queue's progress: what is downloaded grows from the left, and
// the failed links' share is red at the right end.
defineProps<{ done: number; failed: number; complete: boolean; label: string }>();

const percent = (part: number) => Math.round(part * 1000) / 10;
</script>

<template>
  <div
    class="queue-bar"
    :class="{ complete }"
    role="progressbar"
    :aria-label="label"
    :aria-valuenow="Math.round(done * 100)"
    aria-valuemin="0"
    aria-valuemax="100"
  >
    <div class="part done" :style="{ transform: `translateX(${percent(done) - 100}%)` }" />
    <div class="part failed" :style="{ transform: `translateX(${100 - percent(failed)}%)` }" />
  </div>
</template>

<style scoped>
.queue-bar {
  position: relative;
  height: 4px;
  border-radius: 2px;
  background: var(--surface-3);
  overflow: hidden;
}
.part {
  position: absolute;
  inset: 0;
  transition: transform 0.3s linear;
}
.done {
  background: var(--accent-solid);
}
.complete .done {
  background: var(--success);
}
.failed {
  background: var(--danger-solid);
}
</style>
