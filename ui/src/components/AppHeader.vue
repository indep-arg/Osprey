<script setup lang="ts">
// The header bar: a back button off the main screen, the screen's title
// (or the link field, on the Download screen) and the menu that leads
// everywhere else.
import { computed, ref } from "vue";
import { ChevronLeft, Link2, Menu, Plus } from "@lucide/vue";
import { t } from "../lib/i18n";
import { addLinks, canOpen, navigate, store } from "../lib/store";
import MainMenu from "./MainMenu.vue";

const menuOpen = ref(store.dev.menu);
const menuButton = ref<HTMLButtonElement>();
const linkPlaceholder = computed(() => {
  const clipboard = store.clipboardOffer;
  return !store.input.trim() && clipboard ? clipboard : t("Paste a video or playlist link...");
});

// Blue only while Download has nothing to start, so there is one blue
// button at a time.
const hasLink = computed(
  () =>
    (store.input.trim() !== "" || store.clipboardOffer !== "") && !store.snap?.queue.hasQueued,
);

const title = computed(() => {
  switch (store.page) {
    case "setup":
      // With the tools bundled, Setup only lists them.
      return store.snap?.setup.bundled ? t("Components") : t("Setup");
    case "settings":
      return t("Settings");
    case "about":
      return t("About");
    default:
      return "";
  }
});

// The first-launch welcome has its own title and no back button.
const welcoming = computed(() => store.page === "setup" && store.snap?.setup.welcoming);
const canGoBack = computed(() => store.page !== "download" && canOpen("download"));

// A text field drops line breaks when pasting, which would join several
// links into one. Replace them with spaces instead.
function paste(event: ClipboardEvent) {
  const text = event.clipboardData?.getData("text");
  if (!text || !/[\r\n]/.test(text)) return;
  event.preventDefault();
  const field = event.target as HTMLInputElement;
  const [from, to] = [field.selectionStart ?? field.value.length, field.selectionEnd ?? field.value.length];
  const flat = text.trim().replace(/\s+/g, " ");
  store.input = field.value.slice(0, from) + flat + field.value.slice(to);
}
</script>

<template>
  <header class="header" :class="{ main: store.page === 'download' }">
    <div class="side">
      <!-- Hidden, not disabled, when there is nowhere to go back to. -->
      <button
        v-if="canGoBack"
        class="icon-btn"
        :title="t('Back')"
        :aria-label="t('Back')"
        @click="navigate('download')"
      >
        <ChevronLeft />
      </button>
    </div>

    <!-- As wide as the page's content below it, so the two line up. -->
    <div class="center">
      <form v-if="store.page === 'download'" class="link" @submit.prevent="addLinks">
        <label class="link-field">
          <Link2 />
          <input
            v-model="store.input"
            type="text"
            spellcheck="false"
            autocomplete="off"
            :placeholder="linkPlaceholder"
            :aria-label="t('Paste a video or playlist link...')"
            @paste="paste"
          />
        </label>
        <button type="submit" class="btn" :class="{ 'btn-primary': hasLink }">
          <Plus /> {{ t("Add") }}
        </button>
      </form>
      <h1 v-else-if="!welcoming" class="title">{{ title }}</h1>
    </div>

    <div class="side end">
      <button
        ref="menuButton"
        class="icon-btn"
        :class="{ active: menuOpen }"
        :title="t('Menu')"
        :aria-label="t('Menu')"
        aria-haspopup="menu"
        :aria-expanded="menuOpen"
        @click="menuOpen = !menuOpen"
      >
        <Menu />
      </button>
    </div>
    <MainMenu v-if="menuOpen" :button="menuButton" @close="menuOpen = false" />
  </header>
</template>

<style scoped>
.header {
  position: relative;
  z-index: 20;
  display: flex;
  align-items: center;
  flex: none;
  /* The line goes outside the height: it is 0.67px at 150% scaling, which
     would leave everything in the bar between two pixels. */
  box-sizing: content-box;
  height: var(--header-height);
  padding: 0 12px;
  border-bottom: 1px solid var(--border);
  background: var(--header);
}
.side {
  display: flex;
  flex: none;
  width: 44px;
}
.side.end {
  justify-content: flex-end;
}
.center {
  flex: 1;
  min-width: 0;
  max-width: calc(var(--page-width) - 24px);
  margin: 0 auto;
  padding: 0 12px;
}
/* Too narrow for the menu to fit beside the page's column: the field starts
   where the list does and the menu ends where it does. */
@media (max-width: 967px) {
  .main {
    /* The same gutters as the screen below, where scrollbars take room. */
    overflow: hidden;
    scrollbar-gutter: stable both-edges;
    padding: 0;
    --edge: max(24px, calc((100% - var(--page-width)) / 2 + 24px));
  }
  .main .side:not(.end) {
    display: none;
  }
  .main .center {
    margin: 0 0 0 var(--edge);
    padding: 0;
  }
  .main .side.end {
    margin-right: var(--edge);
  }
}
.title {
  font-size: var(--text-l);
  line-height: var(--line-l);
  font-weight: 600;
  text-align: center;
}
.link {
  display: flex;
  align-items: center;
  gap: 8px;
}
.link-field {
  display: flex;
  align-items: center;
  flex: 1;
  gap: 10px;
  min-width: 0;
  height: 36px;
  padding: 0 12px;
  border: 1px solid var(--control-border);
  border-radius: var(--radius-s);
  background: var(--inset);
  cursor: text;
  transition:
    border-color 0.15s var(--ease),
    box-shadow 0.15s var(--ease);
}
.link-field:hover {
  border-color: var(--control-border);
}
.link-field:focus-within {
  border-color: var(--accent);
  box-shadow: 0 0 0 3px var(--accent-soft);
}
.link-field svg {
  width: 16px;
  height: 16px;
  flex: none;
  color: var(--faint);
}
.link-field input {
  flex: 1;
  min-width: 0;
  padding: 0;
  border: none;
  outline: none;
  background: transparent;
  user-select: text;
}
.link-field input::placeholder {
  color: var(--faint);
}
</style>
