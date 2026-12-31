<script setup lang="ts">
// The dropdown used for every choice in the app. The list is teleported
// to the body so a card near the bottom can't clip it.
import { computed, nextTick, onBeforeUnmount, ref } from "vue";
import { Check, ChevronDown } from "@lucide/vue";
import type { Choice } from "../lib/api";

// The list is a second root, so classes from outside go to the button by hand.
defineOptions({ inheritAttrs: false });
const props = defineProps<{
  modelValue: string;
  options: Choice[];
  small?: boolean;
  disabled?: boolean;
  label?: string;
  /** Shown on the button instead of the chosen option's label. */
  text?: string;
  /** Lines the list up with the button's right edge. */
  end?: boolean;
}>();
const emit = defineEmits<{ "update:modelValue": [value: string] }>();

const open = ref(false);
// The options as they were when the list opened. A lookup that ends meanwhile
// can remove some, and the rest would move under the pointer.
const shown = ref<Choice[]>([]);
const active = ref(0);
const button = ref<HTMLButtonElement>();
const list = ref<HTMLElement>();
const place = ref({
  left: "0px",
  top: "0px",
  minWidth: "0px",
  maxHeight: "0px",
  transformOrigin: "top left",
});

const current = computed(() => props.options.find((o) => o.key === props.modelValue));

/** A length that ends on a whole pixel of the screen, at any scaling. */
const snap = (length: number) =>
  `${Math.round(length * window.devicePixelRatio) / window.devicePixelRatio}px`;

// Placed from the list's real size, so call it once the list is there.
function position() {
  const box = button.value?.getBoundingClientRect();
  if (!box || !list.value) return;
  const gap = 6;
  const width = Math.max(list.value.offsetWidth, box.width);
  const wanted = Math.min(list.value.scrollHeight + 2, 320);
  const left = props.end ? box.right - width : box.left;
  const below = window.innerHeight - box.bottom - gap - 8;
  const above = box.top - gap - 8;
  // Open below if it fits, or if there is more room below than above.
  const down = below >= wanted || below >= above;
  const height = Math.max(120, Math.min(wanted, down ? below : above));
  place.value = {
    left: snap(Math.max(8, Math.min(left, window.innerWidth - width - 8))),
    top: snap(down ? box.bottom + gap : box.top - gap - height),
    minWidth: `${box.width}px`,
    maxHeight: `${height}px`,
    // Scale from the edge next to the button.
    transformOrigin: `${down ? "top" : "bottom"} ${props.end ? "right" : "left"}`,
  };
}

function close() {
  if (!open.value) return;
  open.value = false;
  window.removeEventListener("resize", close);
  window.removeEventListener("scroll", close, true);
  window.removeEventListener("blur", close);
}

async function show() {
  if (props.disabled) return;
  shown.value = props.options;
  active.value = Math.max(
    0,
    props.options.findIndex((o) => o.key === props.modelValue),
  );
  place.value = { ...place.value, maxHeight: "320px" };
  open.value = true;
  // Close on resize, scroll or blur, since the list doesn't follow the button.
  window.addEventListener("resize", close);
  window.addEventListener("scroll", close, true);
  window.addEventListener("blur", close);
  await nextTick();
  position();
  await nextTick();
  list.value?.querySelector<HTMLElement>(".active")?.scrollIntoView({ block: "nearest" });
}

function pick(option: Choice) {
  close();
  button.value?.focus();
  if (option.key !== props.modelValue) emit("update:modelValue", option.key);
}

function step(by: number) {
  const count = shown.value.length;
  active.value = (active.value + by + count) % count;
  void nextTick(() =>
    list.value?.querySelector<HTMLElement>(".active")?.scrollIntoView({ block: "nearest" }),
  );
}

function key(event: KeyboardEvent) {
  if (!open.value) {
    if (["ArrowDown", "ArrowUp", "Enter", " "].includes(event.key)) {
      event.preventDefault();
      void show();
    }
    return;
  }
  switch (event.key) {
    case "ArrowDown":
      event.preventDefault();
      step(1);
      break;
    case "ArrowUp":
      event.preventDefault();
      step(-1);
      break;
    case "Home":
      event.preventDefault();
      active.value = 0;
      break;
    case "End":
      event.preventDefault();
      active.value = shown.value.length - 1;
      break;
    case "Enter":
    case " ":
      event.preventDefault();
      pick(shown.value[active.value]);
      break;
    case "Escape":
    case "Tab":
      close();
      break;
  }
}

onBeforeUnmount(close);
</script>

<template>
  <button
    ref="button"
    type="button"
    v-bind="$attrs"
    class="select"
    :class="{ small, open }"
    :disabled="disabled"
    role="combobox"
    aria-haspopup="listbox"
    :aria-expanded="open"
    :aria-label="label"
    @click="open ? close() : show()"
    @keydown="key"
  >
    <span class="value">{{ text ?? current?.label ?? modelValue }}</span>
    <ChevronDown class="arrow" />
  </button>
  <Teleport to="body">
    <Transition name="pop">
      <div v-if="open" class="select-layer" @mousedown.self="close">
        <div ref="list" class="select-list" :style="place" role="listbox">
          <div
            v-for="(option, index) in shown"
            :key="option.key"
            class="option"
            :class="{
              active: index === active,
              chosen: option.key === modelValue,
              divided: option.divided,
            }"
            role="option"
            :aria-selected="option.key === modelValue"
            @mouseenter="active = index"
            @click="pick(option)"
          >
            <span>{{ option.label }}</span>
            <Check v-if="option.key === modelValue" class="tick" />
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.select {
  display: inline-flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  width: 100%;
  height: 36px;
  padding: 0 10px 0 12px;
  border: 1px solid var(--control-border);
  border-radius: var(--radius-s);
  background: var(--inset);
  text-align: left;
  cursor: pointer;
  transition:
    border-color 0.15s var(--ease),
    box-shadow 0.15s var(--ease),
    background 0.15s var(--ease);
}
.select:hover:not(:disabled) {
  border-color: var(--control-border);
}
.select.open {
  border-color: var(--accent);
  box-shadow: 0 0 0 3px var(--accent-soft);
}
.select:disabled {
  opacity: 0.5;
  cursor: default;
}
.select.small {
  width: auto;
  height: 32px;
  padding: 0 8px 0 10px;
  gap: 6px;
  font-size: var(--text-s);
  line-height: var(--line-s);
}
.value {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.arrow {
  width: 16px;
  height: 16px;
  flex: none;
  color: var(--muted);
  transition: transform 0.18s var(--ease);
}
.open .arrow {
  transform: rotate(180deg);
}
</style>

<style>
/* Outside the component's own element (it is teleported to the body). */
.select-layer {
  position: fixed;
  inset: 0;
  z-index: 100;
}
.select-list {
  position: fixed;
  overflow-y: auto;
  padding: 6px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-m);
  background: var(--surface);
  box-shadow: var(--shadow-pop);
}
.select-list .option {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  min-height: 34px;
  padding: 6px 10px;
  border-radius: var(--radius-s);
  white-space: nowrap;
  cursor: pointer;
}
.select-list .option.divided {
  position: relative;
  margin-top: 12px;
}
.select-list .option.divided::before {
  content: "";
  position: absolute;
  top: -6px;
  right: 0;
  left: 0;
  border-top: 1px solid var(--border);
}
.select-list .option.active {
  background: var(--tonal);
}
.select-list .option.chosen {
  color: var(--accent);
  font-weight: 600;
}
.select-list .tick {
  width: 16px;
  height: 16px;
  flex: none;
}
.pop-enter-active {
  transition: opacity 0.12s var(--ease);
}
.pop-enter-active .select-list,
.pop-enter-active .menu {
  transition:
    transform 0.14s var(--ease),
    opacity 0.12s var(--ease);
}
.pop-leave-active {
  transition: opacity 0.1s var(--ease);
}
.pop-enter-from,
.pop-leave-to {
  opacity: 0;
}
.pop-enter-from .select-list,
.pop-enter-from .menu {
  transform: translateY(-4px) scale(0.98);
}
</style>
