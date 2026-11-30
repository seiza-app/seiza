<script lang="ts" setup>
import { breakMinuteChoices, limitMinuteChoices, type VisitLimit } from '@lock-in/core';
import { computed } from 'vue';
import Icon from './Icon.vue';

// A time limit on each visit to a site that's allowed or tamed (packages/core/src/visitLimit.ts),
// the same control as the extension's (apps/extension/components/TimeLimit.vue): the minutes a
// visit gets, then an optional break. Off, it's one worded key to add one, so a long list of
// sites stays quiet. The extension does the locking.

const props = defineProps<{
  siteName: string;
  /** When it applies, for the line under it: "in Deep Work" or "with no session running". */
  when?: string;
}>();
const limit = defineModel<VisitLimit | undefined>({ required: true });

// A saved value that isn't one of the choices (set in the app, say) is offered as well.
const withSaved = (choices: readonly number[], saved: number | undefined) =>
  saved && !choices.includes(saved) ? [...choices, saved].sort((a, b) => a - b) : [...choices];
const minutes = computed(() => withSaved(limitMinuteChoices, limit.value?.minutes));
const breaks = computed(() => withSaved(breakMinuteChoices, limit.value?.breakMinutes));

const setMinutes = (value: number | undefined) =>
  (limit.value = value ? { ...limit.value, minutes: value } : undefined);
const setBreak = (value: number | undefined) => {
  if (!limit.value) return;
  const { breakMinutes: _previous, ...rest } = limit.value;
  limit.value = value ? { ...rest, breakMinutes: value } : rest;
};

const note = computed(() => {
  const l = limit.value;
  if (!l) return '';
  const visit = `Each visit to ${props.siteName}${props.when ? ` ${props.when}` : ''} gets ${l.minutes} min, then its tab locks.`;
  return l.breakMinutes
    ? `${visit} ${props.siteName} then stays locked for ${l.breakMinutes} min, in every tab.`
    : `${visit} Leave and come back for another visit.`;
});
</script>

<template>
  <div class="limit">
    <button v-if="!limit" type="button" class="key" @click="setMinutes(limitMinuteChoices[1])">
      <Icon name="plus" />Add a time limit
    </button>
    <template v-else>
      <div class="row">
        <span class="label">Time limit</span>
        <div class="choices" role="radiogroup" :aria-label="`${siteName} time limit`">
          <button type="button" role="radio" :aria-checked="false" @click="setMinutes(undefined)">Off</button>
          <button
            v-for="value in minutes"
            :key="value"
            type="button"
            role="radio"
            :aria-checked="limit.minutes === value"
            @click="setMinutes(value)"
          >
            {{ value }} min
          </button>
        </div>
      </div>
      <div class="row">
        <span class="label">Then a break</span>
        <div class="choices" role="radiogroup" :aria-label="`${siteName} break after a visit`">
          <button type="button" role="radio" :aria-checked="!limit.breakMinutes" @click="setBreak(undefined)">
            None
          </button>
          <button
            v-for="value in breaks"
            :key="value"
            type="button"
            role="radio"
            :aria-checked="limit.breakMinutes === value"
            @click="setBreak(value)"
          >
            {{ value }} min
          </button>
        </div>
      </div>
      <p class="note">{{ note }}</p>
    </template>
  </div>
</template>

<style scoped>
.limit {
  display: grid;
  gap: 6px;
  justify-items: start;
}

.row {
  display: grid;
  grid-template-columns: 96px 1fr;
  align-items: center;
  gap: 8px;
  width: 100%;
}

.label {
  color: var(--dim);
  font-size: 13px;
}

/* Spelled-out choices in a hairline frame, the picked one lit with a star, like SegmentedControl. */
.choices {
  display: flex;
  flex-wrap: wrap;
  gap: 2px;
  padding: 2px;
  border: 1px solid var(--line);
  border-radius: 4px;
  background: rgb(8 11 22 / 0.55);
}

.choices button {
  flex: 1;
  padding: 5px 4px;
  border-radius: 2px;
  background: none;
  color: var(--act);
  font-size: 12px;
  white-space: nowrap;
  transition:
    color 300ms,
    background-color 300ms;
}

.choices button:hover {
  background: var(--act-fill);
}

.choices button[aria-checked='true'] {
  background: rgb(245 200 107 / 0.06);
  color: var(--starlight);
}

.choices button[aria-checked='true']::before {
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

.choices button:focus-visible {
  outline-offset: -2px;
}

.note {
  margin: 0;
  color: var(--dim);
  font-size: 12px;
  line-height: 1.45;
}

@media (max-width: 400px) {
  .row {
    grid-template-columns: 1fr;
    gap: 4px;
  }
}
</style>
