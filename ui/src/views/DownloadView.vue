<script setup lang="ts">
// The Download screen: the queue, how far it is, and its activity log.
import { computed, nextTick, ref, type ComponentPublicInstance } from "vue";
import {
  Download,
  FolderOpen,
  ListTree,
  Sparkles,
  Square,
  Trash2,
  TriangleAlert,
} from "@lucide/vue";
import { api, type Snapshot } from "../lib/api";
import { t, tn } from "../lib/i18n";
import { checkForUpdates, store } from "../lib/store";
import LogPanel from "../components/LogPanel.vue";
import QueueBar from "../components/QueueBar.vue";
import QueueRow from "../components/QueueRow.vue";

const props = defineProps<{ snap: Snapshot }>();

// The activity log is hidden until the user opens it.
const showLog = ref(false);

// The list scrolls in the page's right padding. Its scrollbar is 10px wide
// in WebView2 but floats over the content in WebKitGTK, so the lane is sized
// from the real width to keep the list lined up with the footer.
function fitLane(el: Element | ComponentPublicInstance | null) {
  if (!(el instanceof HTMLElement)) return;
  // On the first render the list isn't in the document yet and measures 0.
  void nextTick(() => {
    const scrollbar = el.offsetWidth - el.clientWidth;
    el.style.marginRight = `${-(scrollbar + 4)}px`;
  });
}

const queue = computed(() => props.snap.queue);
const total = computed(() => queue.value.items.length);

// Failed links are counted separately, so a queue where nothing worked
// never says "All done.".
const summary = computed(() => {
  const failed = queue.value.failed;
  const counts = { done: queue.value.done - failed, total: total.value };
  if (queue.value.running) {
    return failed
      ? tn(
          "Downloading: {done} of {total} complete, {n} failed",
          "Downloading: {done} of {total} complete, {n} failed",
          failed,
          counts,
        )
      : t("Downloading: {done} of {total} complete", counts);
  }
  if (queue.value.done === total.value) {
    return failed
      ? tn(
          "Queue finished with {n} failed download.",
          "Queue finished with {n} failed downloads.",
          failed,
        )
      : t("All done.");
  }
  return failed
    ? tn(
        "Queue ready: {done} of {total} complete, {n} failed",
        "Queue ready: {done} of {total} complete, {n} failed",
        failed,
        counts,
      )
    : t("Queue ready: {done} of {total} complete", counts);
});

// Sites change often and yt-dlp keeps up within days, so an old yt-dlp is
// the usual reason downloads start failing. A bundled yt-dlp is updated by
// updating Osprey.
const staleNotice = computed(() => {
  const age = props.snap.setup.ytdlpAge;
  if (age === null) return null;
  return props.snap.setup.bundled
    ? tn(
        "The installed version of yt-dlp is {n} day old. Sites change often; if a download fails, update Osprey using the same method you used to install it.",
        "The installed version of yt-dlp is {n} days old. Sites change often; if a download fails, update Osprey using the same method you used to install it.",
        age,
      )
    : tn(
        "The installed version of yt-dlp is {n} day old. Sites change often; if a download fails, update yt-dlp first.",
        "The installed version of yt-dlp is {n} days old. Sites change often; if a download fails, update yt-dlp first.",
        age,
      );
});
const summaryTone = computed(() => {
  if (queue.value.failed === 0) return "muted";
  return queue.value.failed === total.value ? "danger-text" : "warning-text";
});
const canUpdateTools = computed(() => !queue.value.usesTools && props.snap.setup.job === null);
</script>

<template>
  <div class="queue page">
    <!-- Notices are inside the page, aligned with the content below. -->
    <div v-if="snap.appUpdate" class="notice update">
      <Sparkles />
      <span class="notice-text">
        {{ t("Osprey {version} is available.", { version: snap.appUpdate }) }}
      </span>
      <button class="btn btn-small btn-primary" @click="api.openLink('releases')">
        {{ t("What's new") }}
      </button>
      <button class="btn btn-small" @click="api.dismissUpdate()">{{ t("Later") }}</button>
    </div>
    <div v-if="staleNotice" class="notice stale">
      <TriangleAlert />
      <span class="notice-text">{{ staleNotice }}</span>
      <button
        v-if="!snap.setup.bundled"
        class="btn btn-small"
        :disabled="!canUpdateTools"
        @click="checkForUpdates"
      >
        {{ t("Check for updates") }}
      </button>
    </div>

    <div v-if="total === 0" class="empty">
      <h2>{{ t("Add a link to get started") }}</h2>
      <p class="muted">{{ t("Paste a YouTube or other supported link in the box above.") }}</p>
      <p class="caption muted">
        {{
          t(
            "Copy a link and return to Osprey: it will appear in the field above. You can also paste with Ctrl+V.",
          )
        }}
      </p>
    </div>
    <div v-else :ref="fitLane" class="list-scroll">
      <TransitionGroup name="list" tag="div" class="list">
        <QueueRow v-for="item in queue.items" :key="item.id" :item="item" />
      </TransitionGroup>
    </div>

    <footer class="footer">
      <div v-if="total > 0" class="progress">
        <span class="summary" :class="summaryTone">{{ summary }}</span>
        <!-- No bar until the queue has started. -->
        <QueueBar
          v-if="queue.running || queue.done > 0 || queue.fraction > 0"
          :label="summary"
          :done="queue.fraction"
          :failed="queue.failed / total"
          :complete="queue.done === total && queue.failed === 0"
        />
      </div>
      <p v-if="queue.problem" class="problem danger-text">{{ queue.problem }}</p>
      <div class="actions">
        <button v-if="queue.running" class="btn stop" @click="api.queue('stop')">
          <Square /> {{ queue.recording ? t("Stop and save") : t("Stop") }}
        </button>
        <!-- Greyed out until there is something to download. -->
        <button
          v-else
          class="btn"
          :class="{ 'btn-primary': queue.hasQueued }"
          :disabled="!queue.hasQueued"
          @click="api.queue('start')"
        >
          <Download /> {{ t("Download") }}
        </button>
        <button class="btn" @click="api.queue('folder')">
          <FolderOpen /> {{ t("Open downloads") }}
        </button>
        <button v-if="queue.hasFinished" class="btn" @click="api.queue('clear')">
          <Trash2 /> {{ t("Clear finished") }}
        </button>
        <span class="spacer" />
        <button
          class="btn btn-ghost"
          :class="{ active: showLog }"
          :aria-expanded="showLog"
          @click="showLog = !showLog"
        >
          <ListTree /> {{ t("Activity") }}
        </button>
      </div>
      <div v-if="showLog" class="log">
        <LogPanel
          :lines="store.logs.queue.lines"
          :empty="t('No activity yet. Download steps will appear here.')"
        />
      </div>
    </footer>
  </div>
</template>

<style scoped>
.queue {
  display: flex;
  flex-direction: column;
  gap: 16px;
  height: 100%;
}
.update {
  --tone: var(--accent);
}
.stale {
  --tone: var(--warning);
}
.empty {
  display: flex;
  flex: 1;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding-bottom: 6%;
  text-align: center;
}
.empty h2 {
  margin-bottom: 2px;
  font-size: var(--text-2xl);
  line-height: var(--line-2xl);
  font-weight: 600;
  letter-spacing: -0.015em;
}
.empty .caption {
  max-width: 420px;
}
/* Scrolls in its own column, so the scrollbar doesn't cover the list's edge. */
.list-scroll {
  flex: 1;
  min-height: 0;
  margin-right: -14px;
  padding-right: 4px;
  /* Always there, so the scrollbar's width doesn't change (see fitLane). */
  overflow-y: scroll;
}
.list {
  position: relative;
  display: flex;
  flex-direction: column;
  border-radius: var(--radius-l);
  box-shadow: var(--shadow);
  overflow: hidden;
}
/* The border's top and bottom, with the corners, drawn over the first and
   last rows. They keep their size:
   WebKitGTK can leave old corners behind on a rounded box that grows. */
.list::before,
.list::after {
  content: "";
  position: absolute;
  z-index: 2;
  right: 0;
  left: 0;
  height: var(--radius-l);
  border: 1px solid var(--border-solid);
  pointer-events: none;
}
.list::before {
  top: 0;
  border-bottom: 0;
  border-radius: var(--radius-l) var(--radius-l) 0 0;
}
.list::after {
  bottom: 0;
  border-top: 0;
  border-radius: 0 0 var(--radius-l) var(--radius-l);
}
.footer {
  display: flex;
  flex: none;
  flex-direction: column;
  gap: 12px;
}
.progress {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.summary {
  font-size: var(--text-s);
  font-weight: 500;
  line-height: 18px;
  font-variant-numeric: tabular-nums;
}
.summary.muted {
  color: var(--text);
}
.stop svg {
  color: var(--danger);
}
.actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.problem {
  font-size: var(--text-s);
  line-height: 18px;
}
.log {
  height: 168px;
}
</style>
