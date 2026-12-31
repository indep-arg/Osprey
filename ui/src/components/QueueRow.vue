<script setup lang="ts">
// One queue item in two lines: thumbnail, title, a line with its details or
// state, and the actions available now. Every row shares the same columns.
import { computed, ref } from "vue";
import {
  Check,
  CircleCheck,
  CircleX,
  Copy,
  FileVideo,
  FolderOpen,
  LoaderCircle,
  Pause,
  Play,
  Radio,
  RotateCcw,
  Square,
  TriangleAlert,
  X,
} from "@lucide/vue";
import { api, type Item } from "../lib/api";
import { amount, clock, duration, fraction, percent, size } from "../lib/format";
import { t, tn } from "../lib/i18n";
import { choices } from "../lib/store";
import ProgressBar from "./ProgressBar.vue";
import UiSelect from "./UiSelect.vue";

const props = defineProps<{ item: Item }>();

const title = computed(() => props.item.title ?? props.item.url);
const running = computed(() => props.item.status === "downloading");
const lookupFailed = computed(
  () => props.item.status === "queued" && props.item.lookup === "failed",
);

// What to download and its quality, in one list.
const format = computed(() =>
  props.item.kind === "video" ? `video:${props.item.quality}` : props.item.kind,
);
const formatText = computed(() => {
  const { kind, quality, resolution } = props.item;
  if (kind !== "video") return t("Audio only");
  if (resolution) return t("Video · {quality}", { quality: resolution });
  if (quality === "best") return t("Video · {quality}", { quality: t("Best") });
  // Only the cap is known: "Up to 1080p".
  return choices("quality").find((choice) => choice.key === quality)?.label ?? quality;
});
const formats = computed(() => [
  ...choices("quality")
    .filter((choice) => props.item.qualities.includes(choice.key))
    .map((choice) => ({
      key: `video:${choice.key}`,
      // "Best available" says which resolution that is.
      label:
        choice.key === "best" && props.item.bestResolution
          ? `${choice.label} (${props.item.bestResolution})`
          : choice.label,
    })),
  ...choices("kind")
    .filter((choice) => choice.key !== "video")
    .map((choice) => ({ ...choice, divided: true })),
]);
function pickFormat(key: string) {
  const [kind, quality] = key.split(":");
  if (kind !== props.item.kind) void api.queue("kind", props.item.id, kind);
  if (quality && quality !== props.item.quality) {
    void api.queue("quality", props.item.id, quality);
  }
}

const browsers = computed(() =>
  choices("cookies_browser").filter((choice) => choice.key !== "none"),
);

const details = computed(() => {
  const item = props.item;
  const parts: string[] = [];
  if (item.playlist) {
    parts.push(
      item.playlistCount === null
        ? t("Playlist")
        : tn("Playlist, {n} video", "Playlist, {n} videos", item.playlistCount),
    );
  }
  if (item.duration !== null) parts.push(clock(item.duration));
  if (item.size !== null) parts.push(`~${size(item.size)}`);
  return parts;
});

/** How full the row is, or null when it shows no fill. */
const filling = computed(() => {
  const progress = props.item.progress;
  if (!running.value || !progress || progress.processing || !progress.total) return null;
  return fraction(progress.downloaded, progress.total);
});

const progressText = computed(() => {
  const progress = props.item.progress;
  if (props.item.stopping) return t("Stopping...");
  if (!progress) return "";
  if (progress.processing) return t("Processing");
  if (progress.downloaded === 0) return t("Starting...");
  const parts = [amount(progress.downloaded, progress.total)];
  if (props.item.live) parts.unshift(t("Recording live"));
  if (progress.speed !== null) parts.push(`${size(progress.speed, true)}/s`);
  if (progress.eta !== null) parts.push(t("{time} left", { time: duration(progress.eta) }));
  return parts.join(" · ");
});

/** The second line: its text, and the icon and color of its state. */
const state = computed(() => {
  const item = props.item;
  const more = [item.resolution, ...details.value].filter(Boolean);
  const line = (first: string) => [first, ...more].join(" · ");
  if (item.status === "failed") return { icon: CircleX, tone: "bad", text: item.error ?? "" };
  if (item.status === "completed") {
    if (item.withoutThumbnail) {
      return { icon: CircleCheck, tone: "good", text: line(t("Completed, without thumbnail")) };
    }
    return item.path
      ? { icon: CircleCheck, tone: "good", text: line(t("Completed")) }
      : { icon: CircleCheck, tone: "", text: t("Nothing new to download") };
  }
  if (running.value) return { icon: item.live ? Radio : null, tone: "", text: progressText.value };
  if (item.lookup === "fetching") {
    return { icon: null, tone: "", text: t("Looking up this link...") };
  }
  // It can be resumed all the same; the Retry button says what failed.
  if (lookupFailed.value && (!item.paused || item.needsCookies)) {
    return {
      icon: TriangleAlert,
      tone: "warn",
      text: item.lookupError || t("Could not look this link up."),
    };
  }
  if (item.paused) {
    return {
      icon: Pause,
      tone: "",
      text: line(
        item.pausedAt === null
          ? t("Paused")
          : t("Paused at {percent}", { percent: percent(item.pausedAt) }),
      ),
    };
  }
  return { icon: null, tone: "", text: details.value.join(" · ") || t("Queued") };
});

const canRetry = computed(() => props.item.status === "failed" || lookupFailed.value);

// Show a check mark for a moment after copying, so the user knows it worked.
const copied = ref(false);
async function copy() {
  await api.queue("copy", props.item.id);
  copied.value = true;
  setTimeout(() => (copied.value = false), 1400);
}
</script>

<template>
  <article class="item" :class="{ running, crowded: item.needsCookies }">
    <Transition name="fade">
      <div
        v-if="filling !== null"
        class="catch"
        role="progressbar"
        :aria-label="title"
        :aria-valuenow="Math.round(filling * 100)"
        aria-valuemin="0"
        aria-valuemax="100"
        :style="{ transform: `translateX(${(filling - 1) * 100}%)` }"
      />
    </Transition>

    <div class="thumb">
      <img
        v-if="item.thumbnail"
        :src="api.thumbnail(item.id)"
        alt=""
        loading="lazy"
        decoding="async"
        draggable="false"
      />
      <LoaderCircle v-else-if="item.lookup === 'fetching'" class="spin" />
      <FileVideo v-else />
    </div>

    <div class="body">
      <h3 class="title selectable" :title="title">{{ title }}</h3>
      <p class="state" :class="[state.tone, { long: canRetry && state.tone }]">
        <component :is="state.icon" v-if="state.icon" />
        <span class="selectable">{{ state.text }}</span>
      </p>
    </div>

    <!-- Only actions that apply are shown; none are shown disabled. -->
    <div class="actions">
      <button
        v-if="item.paused && item.needsCookies"
        class="icon-btn"
        :title="t('Resume')"
        :aria-label="t('Resume')"
        @click="api.queue('resume', item.id)"
      >
        <Play />
      </button>
      <button
        v-if="item.needsCookies || (item.paused && lookupFailed)"
        class="icon-btn"
        :title="item.needsCookies ? t('Retry') : `${t('Retry')}: ${item.lookupError ?? ''}`"
        :aria-label="t('Retry')"
        @click="api.queue('retry', item.id)"
      >
        <RotateCcw />
      </button>
      <button
        v-if="item.status === 'completed' && item.path"
        class="icon-btn"
        :title="t('Show in folder')"
        :aria-label="t('Show in folder')"
        @click="api.queue('reveal', item.id)"
      >
        <FolderOpen />
      </button>
      <UiSelect
        v-if="item.status === 'queued'"
        class="format"
        small
        end
        :model-value="format"
        :text="formatText"
        :options="formats"
        :label="t('What to download')"
        @update:model-value="pickFormat"
      />
      <span v-if="filling !== null" class="percent">{{ percent(filling) }}</span>
      <UiSelect
        v-else-if="item.needsCookies"
        class="cookies"
        small
        end
        model-value=""
        :text="t('Use cookies from...')"
        :options="browsers"
        :label="t('Use cookies from...')"
        @update:model-value="api.queue('cookies', item.id, $event)"
      />
      <button
        v-else-if="item.paused"
        class="btn btn-small"
        @click="api.queue('resume', item.id)"
      >
        {{ t("Resume") }}
      </button>
      <button v-else-if="canRetry" class="btn btn-small" @click="api.queue('retry', item.id)">
        {{ t("Retry") }}
      </button>
      <button
        v-else-if="item.status === 'completed' && item.path"
        class="btn btn-small"
        @click="api.queue('open', item.id)"
      >
        {{ t("Open") }}
      </button>

      <!-- Pausing comes before copying, so that Remove doesn't appear under
           the pointer of whoever clicks it twice. -->
      <div class="icons">
        <button
          v-if="running"
          class="icon-btn"
          :disabled="item.stopping"
          :title="item.live ? t('Stop and save') : t('Pause this download')"
          :aria-label="item.live ? t('Stop and save') : t('Pause this download')"
          @click="api.queue('stop_item', item.id)"
        >
          <Square v-if="item.live" />
          <Pause v-else />
        </button>
        <button class="icon-btn" :title="t('Copy link')" :aria-label="t('Copy link')" @click="copy">
          <Check v-if="copied" class="copied" />
          <Copy v-else />
        </button>
        <button
          v-if="!running"
          class="icon-btn"
          :title="t('Remove')"
          :aria-label="t('Remove')"
          @click="api.queue('remove', item.id)"
        >
          <X />
        </button>
      </div>
    </div>

    <!-- Without a known size, or while processing, there is nothing to fill. -->
    <ProgressBar v-if="running && filling === null" class="edge" :label="title" :value="0" unknown />
  </article>
</template>

<style scoped>
.item {
  position: relative;
  display: flex;
  align-items: center;
  gap: 12px;
  min-height: 60px;
  padding: 10px 8px 10px 12px;
  /* The list's sides; DownloadView draws its top and bottom. */
  border: solid var(--border-solid);
  border-width: 0 1px;
  overflow: hidden;
  background: var(--surface);
}
.item.running {
  min-height: 76px;
}
/* The divider takes no height, so every row measures the same. A border, not
   a 1px high box: at 150% scaling that one is drawn 2 pixels thick. */
.item + .item::before {
  content: "";
  position: absolute;
  z-index: 1;
  top: 0;
  right: 0;
  left: 0;
  border-top: 1px solid var(--border);
}
.item > :not(.catch, .edge) {
  position: relative;
}
.catch {
  position: absolute;
  inset: 0;
  background: var(--catch);
  /* Linear, because progress arrives in regular updates. */
  transition:
    transform 0.5s linear,
    opacity 0.2s var(--ease);
}
.item > .edge {
  position: absolute;
  right: 0;
  bottom: 0;
  left: 0;
  height: 2px;
  border-radius: 0;
  background: transparent;
}

/* 16:9 in whole pixels. */
.thumb {
  display: grid;
  flex: none;
  place-items: center;
  width: 64px;
  height: 36px;
  border-radius: var(--radius-s);
  overflow: hidden;
  background: var(--surface-2);
  color: var(--faint);
}
.thumb::after {
  content: "";
  position: absolute;
  inset: 0;
  border-radius: inherit;
  box-shadow: inset 0 0 0 1px var(--image-edge);
  pointer-events: none;
}
.thumb img {
  width: 64px;
  height: 36px;
  object-fit: cover;
}
.thumb svg {
  width: 18px;
  height: 18px;
}

.body {
  flex: 1;
  min-width: 0;
}
.title {
  overflow: hidden;
  font-size: var(--text-m);
  font-weight: 600;
  line-height: 20px;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.running .title {
  font-size: var(--text-l);
  line-height: var(--line-l);
}
.state {
  display: flex;
  align-items: flex-start;
  gap: 6px;
  color: var(--muted);
  font-size: var(--text-s);
  font-variant-numeric: tabular-nums;
  line-height: 18px;
}
.state span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
/* A reason is read whole, so it may take more lines. */
.state.long span {
  overflow-wrap: anywhere;
  white-space: normal;
}
.state svg {
  flex: none;
  width: 14px;
  height: 14px;
  margin-top: 2px;
}
.state.good {
  color: var(--success);
}
.state.warn {
  color: var(--warning);
}
.state.bad {
  color: var(--danger);
}
.percent {
  flex: none;
  font-size: var(--text-xl);
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  line-height: 24px;
}

.actions {
  display: flex;
  flex: none;
  align-items: center;
  gap: 8px;
}
/* Same width on every row, so the dropdowns line up. */
.actions :deep(.format) {
  width: 144px;
}
.actions :deep(.cookies) {
  width: 176px;
}
.actions .btn {
  min-width: 96px;
}
/* The dropdowns leave little room for the reason beside them. */
@media (max-width: 967px) {
  .crowded {
    flex-wrap: wrap;
  }
  .crowded .actions {
    flex-basis: 100%;
    justify-content: flex-end;
  }
}
.icons {
  display: flex;
}
.actions .icon-btn {
  color: var(--faint);
}
.item:hover .actions .icon-btn,
.actions .icon-btn:focus-visible {
  color: var(--muted);
}
.actions .icon-btn:hover {
  color: var(--text);
}
.actions .copied {
  color: var(--success);
}
</style>
