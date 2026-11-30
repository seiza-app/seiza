<script lang="ts" setup>
import { siteLevels, type SiteLevel } from '@lock-in/core';
import { computed } from 'vue';

const props = defineProps<{
  /** The site's name, for screen readers. */
  siteName: string;
  /** Tamed does nothing for sites whose recipe has no toggles yet. */
  canTame: boolean;
  /** Why Tamed can't be picked, in place of the usual line. */
  tameDetail?: string;
}>();
const level = defineModel<SiteLevel>({ required: true });

const levels = computed(() =>
  siteLevels.map((level) =>
    level.id === 'tamed' && !props.canTame
      ? { ...level, detail: props.tameDetail ?? `Nothing to hide on ${props.siteName} yet.` }
      : level,
  ),
);
const index = computed(() => levels.value.findIndex((l) => l.id === level.value));
</script>

<template>
  <div class="levels" role="radiogroup" :aria-label="`${siteName} level`">
    <span class="indicator" aria-hidden="true" :style="{ transform: `translateX(${index * 100}%)` }" />
    <button
      v-for="option in levels"
      :key="option.id"
      type="button"
      role="radio"
      :aria-checked="level === option.id"
      :class="option.id"
      :title="option.detail"
      :disabled="option.id === 'tamed' && !canTame && level !== 'tamed'"
      @click="level = option.id"
    >
      {{ option.label }}
    </button>
  </div>
</template>

<style scoped>
/*
 * A segmented switch like the app's: the levels in the clickable blue in a hairline frame, and the
 * picked one in starlight with a star beside it, over a faint glow that slides to it.
 */
.levels {
  position: relative;
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  padding: 2px;
  border: 1px solid var(--line);
  border-radius: 4px;
  background: rgb(8 11 22 / 0.55);
}

/* Slides under the chosen level. */
.indicator {
  position: absolute;
  top: 2px;
  bottom: 2px;
  left: 2px;
  width: calc((100% - 4px) / 4);
  border-radius: 2px;
  background: rgb(245 200 107 / 0.06);
  transition: transform 450ms var(--spring);
}

button {
  position: relative;
  padding: 6px 2px;
  border-radius: 2px;
  background: none;
  color: var(--act);
  font-size: 12px;
  line-height: 1.3;
  white-space: nowrap;
  transition:
    color 300ms,
    background-color 300ms;
}

button:not(:disabled, [aria-checked='true']):hover {
  background: var(--act-fill);
}

button[aria-checked='true'] {
  color: var(--starlight);
}

button[aria-checked='true']::before {
  content: '';
  display: inline-block;
  width: 4px;
  height: 4px;
  margin: 0 5px 2px 0;
  border-radius: 50%;
  background: #ffe6ad;
  box-shadow: 0 0 5px 1px var(--glow);
  vertical-align: middle;
}

button:disabled {
  cursor: default;
  opacity: 0.35;
}

button:focus-visible {
  outline-offset: -2px;
}

@media (prefers-reduced-motion: reduce) {
  .indicator {
    transition: none;
  }
}
</style>
