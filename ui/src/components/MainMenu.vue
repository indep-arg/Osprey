<script setup lang="ts">
// The header bar's menu: the theme, the language and the screens besides
// Download.
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { Info, Monitor, Moon, Settings, Sun, Wrench } from "@lucide/vue";
import { api } from "../lib/api";
import { t } from "../lib/i18n";
import { canOpen, navigate, setLanguage, setting, store, type Page } from "../lib/store";
import UiSelect from "./UiSelect.vue";

const props = defineProps<{ button?: HTMLElement }>();
const emit = defineEmits<{ close: [] }>();

// The button moves in from the edge on a narrow Download screen.
const right = ref("12px");
function place() {
  const box = props.button?.getBoundingClientRect();
  if (box) right.value = `${Math.round(window.innerWidth - box.right)}px`;
}

const themes = computed(() => [
  { key: "system", label: t("System"), icon: Monitor },
  { key: "light", label: t("Light"), icon: Sun },
  { key: "dark", label: t("Dark"), icon: Moon },
]);

// Each language is listed by its own name, so people who can't read the
// current language can still find theirs.
const languages = computed(() => [
  { key: "", label: t("System language") },
  ...(store.fixed?.languages ?? []),
]);

function go(page: Page) {
  navigate(page);
  emit("close");
}

function escape(event: KeyboardEvent) {
  if (event.key === "Escape") emit("close");
}
onMounted(() => {
  place();
  window.addEventListener("keydown", escape);
  window.addEventListener("resize", place);
});
onBeforeUnmount(() => {
  window.removeEventListener("keydown", escape);
  window.removeEventListener("resize", place);
});
</script>

<template>
  <!-- A click outside the menu closes it without reaching what is
       underneath. -->
  <!-- On the body, outside the header's stacking context, so the layer
       covers the whole window. -->
  <Teleport to="body">
    <div class="menu-layer" @mousedown.self="emit('close')">
    <div class="menu" role="menu" :style="{ right }">
      <!-- The menu stays open, so the other choices can be tried. -->
      <div class="themes" role="radiogroup" :aria-label="t('Theme')">
        <button
          v-for="theme in themes"
          :key="theme.key"
          class="theme"
          :class="{ chosen: setting('theme') === theme.key }"
          role="radio"
          :aria-checked="setting('theme') === theme.key"
          @click="api.setSetting('theme', theme.key)"
        >
          <component :is="theme.icon" />
          {{ theme.label }}
        </button>
      </div>
      <div class="language">
        <UiSelect
          :model-value="setting('language')"
          :options="languages"
          :label="t('Language')"
          @update:model-value="setLanguage"
        />
      </div>
      <hr />
      <button class="entry" role="menuitem" @click="go('settings')">
        <Settings /> {{ t("Settings") }}
      </button>
      <button class="entry" role="menuitem" :disabled="!canOpen('setup')" @click="go('setup')">
        <Wrench />
        {{ store.snap?.setup.bundled ? t("Components") : t("Setup and updates") }}
      </button>
      <button class="entry" role="menuitem" @click="go('about')">
        <Info /> {{ t("About Osprey") }}
      </button>
    </div>
    </div>
  </Teleport>
</template>

<style scoped>
.menu-layer {
  position: fixed;
  inset: 0;
  z-index: 50;
}
.menu {
  position: absolute;
  top: calc(var(--header-height) - 6px);
  display: flex;
  flex-direction: column;
  gap: 4px;
  width: 290px;
  padding: 8px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-l);
  background: var(--surface);
  box-shadow: var(--shadow-pop);
  transform-origin: top right;
  animation: drop 0.16s var(--ease);
}
@keyframes drop {
  from {
    opacity: 0;
    transform: translateY(-6px) scale(0.98);
  }
}
.themes {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 4px;
  padding: 4px;
  border-radius: var(--radius-m);
  background: var(--inset);
}
.theme {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  padding: 8px 4px;
  border: none;
  border-radius: var(--radius-s);
  background: transparent;
  color: var(--muted);
  font-size: var(--text-s);
  line-height: var(--line-s);
  cursor: pointer;
  transition:
    background 0.15s var(--ease),
    color 0.15s var(--ease);
}
.theme svg {
  width: 16px;
  height: 16px;
}
.theme:hover {
  color: var(--text);
}
.theme.chosen {
  background: var(--surface-3);
  color: var(--text);
  font-weight: 600;
}
.language {
  padding: 4px 0;
}
hr {
  width: 100%;
  margin: 2px 0;
  border: none;
  border-top: 1px solid var(--border);
}
.entry {
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
  padding: 10px 12px;
  border: none;
  border-radius: var(--radius-s);
  background: transparent;
  text-align: left;
  cursor: pointer;
  transition: background 0.12s var(--ease);
}
.entry svg {
  width: 17px;
  height: 17px;
  color: var(--muted);
}
.entry:hover:not(:disabled) {
  background: var(--tonal);
}
.entry:disabled {
  opacity: 0.45;
  cursor: default;
}
</style>
