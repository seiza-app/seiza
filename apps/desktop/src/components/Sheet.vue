<script setup lang="ts">
import { nextTick, onMounted, onUnmounted, ref } from 'vue';
import Icon from './Icon.vue';

// A drawer over the page for one group of settings or details, opened from a tile (Profiles,
// Settings) or a worded key (Your week). It opens like a page of a star chart: a faint grid, lit
// corners along its top edge, an italic title, and a line at the top on what it's for. Done, Esc
// or a click outside closes it: it sinks away first, then tells the page, and focus goes back to
// whatever opened it.
defineProps<{
  title: string;
  /** What it belongs to, shown before the title: a profile, or a week. */
  owner?: { name: string; color?: string };
  /** One or two sentences on what this drawer is for. */
  about?: string;
}>();
const emit = defineEmits<{ close: [] }>();

const sheet = ref<HTMLElement>();
let opener: HTMLElement | null = null;

// Shown until it's closed from inside; the page hears about it once it has finished leaving.
const shown = ref(true);
const close = () => (shown.value = false);
function onKey(event: KeyboardEvent) {
  if (event.key === 'Escape') {
    event.stopPropagation();
    close();
  }
}

onMounted(() => {
  opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  void nextTick(() => sheet.value?.focus());
});
onUnmounted(() => opener?.isConnected && opener.focus());
</script>

<template>
  <Teleport to="body">
    <Transition name="fade" appear>
      <div v-if="shown" class="scrim" aria-hidden="true" @click="close" />
    </Transition>
    <Transition name="rise" appear @after-leave="emit('close')">
      <section
        v-if="shown"
        ref="sheet"
        class="sheet"
        role="dialog"
        aria-modal="true"
        :aria-label="owner ? `${owner.name}: ${title}` : title"
        tabindex="-1"
        @keydown="onKey"
      >
        <header>
          <h2>
            <template v-if="owner">
              <span v-if="owner.color" class="dot" :style="{ '--c': owner.color }" aria-hidden="true" />
              <span class="owner">{{ owner.name }} ›</span>
            </template>
            <span class="title">{{ title }}</span>
          </h2>
          <button class="key primary" type="button" @click="close">Done</button>
        </header>
        <div class="body">
          <p v-if="about" class="about">
            <Icon name="help" /><span>{{ about }}</span>
          </p>
          <slot />
        </div>
      </section>
    </Transition>
  </Teleport>
</template>

<style scoped>
.scrim {
  position: fixed;
  inset: 0;
  z-index: 20;
  background: rgb(4 6 14 / 0.6);
}

.sheet {
  position: fixed;
  inset: 64px 0 0;
  z-index: 21;
  display: flex;
  flex-direction: column;
  max-width: 480px;
  margin: 0 auto;
  border-top: 1px solid rgb(220 228 255 / 0.18);
  border-radius: 6px 6px 0 0;
  outline: none;
  background:
    linear-gradient(rgb(220 228 255 / 0.03) 1px, transparent 1px) 0 0 / 28px 28px,
    linear-gradient(90deg, rgb(220 228 255 / 0.03) 1px, transparent 1px) 0 0 / 28px 28px,
    rgb(11 15 30 / 0.98);
  box-shadow: 0 -12px 40px rgb(0 0 0 / 0.5);
}

/* Lit corners along the top edge. */
.sheet::before {
  content: '';
  position: absolute;
  inset: -1px 0 auto;
  height: 12px;
  pointer-events: none;
  background:
    linear-gradient(var(--tick-bright), var(--tick-bright)) top left / 12px 1px no-repeat,
    linear-gradient(var(--tick-bright), var(--tick-bright)) top left / 1px 12px no-repeat,
    linear-gradient(var(--tick-bright), var(--tick-bright)) top right / 12px 1px no-repeat,
    linear-gradient(var(--tick-bright), var(--tick-bright)) top right / 1px 12px no-repeat;
}

header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 16px 10px;
  border-bottom: 1px solid var(--line);
}

h2 {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  margin: 0;
  font-weight: 400;
}

.owner {
  flex: none;
  color: var(--dim);
  font-size: 14px;
}

.title {
  overflow: hidden;
  font: italic 400 18px var(--serif);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.body {
  flex: 1;
  overflow-y: auto;
  padding: 14px 16px 28px;
  scrollbar-width: thin;
  scrollbar-color: rgb(220 228 255 / 0.15) transparent;
}

.about {
  display: flex;
  gap: 9px;
  margin: 0 0 16px;
  padding: 10px 12px;
  border-radius: 4px;
  background: rgb(185 204 255 / 0.06);
  color: #d3d9ec;
  font-size: 12.5px;
  line-height: 1.5;
}

.about .icon {
  margin-top: 2px;
  color: var(--act);
}

/* Rises in, and sinks away a little quicker when closed. */
.fade-enter-active {
  transition: opacity 250ms;
}

.fade-leave-active {
  transition: opacity 220ms;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}

.rise-enter-active {
  transition:
    opacity 380ms var(--ease),
    translate 380ms var(--ease);
}

.rise-leave-active {
  transition:
    opacity 220ms ease-in,
    translate 220ms ease-in;
}

.rise-enter-from,
.rise-leave-to {
  translate: 0 40px;
  opacity: 0;
}

@media (prefers-reduced-motion: reduce) {
  .fade-enter-active,
  .fade-leave-active,
  .rise-enter-active,
  .rise-leave-active {
    transition: none;
  }
}
</style>
