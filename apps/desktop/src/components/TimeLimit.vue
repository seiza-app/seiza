<script lang="ts" setup>
import { breakMinuteChoices, limitMinuteChoices, type VisitLimit } from '@lock-in/core';
import { computed } from 'vue';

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
    ? `${visit} ${props.siteName} then stays locked in every tab for ${l.breakMinutes} min.`
    : `${visit} Leave and come back for another visit.`;
});
</script>

<template>
  <div class="limit">
    <button v-if="!limit" type="button" class="add" @click="setMinutes(limitMinuteChoices[1])">
      + Add a time limit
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
  margin-top: 8px;
}

/* Off: one quiet worded key. */
.add {
  padding: 4px 0;
  background: none;
  color: var(--faint);
  font: 10px/1.5 var(--mono);
  letter-spacing: 0.08em;
  text-transform: uppercase;
  transition: color 300ms;
}

.add:hover {
  color: var(--starlight);
}

.row {
  display: grid;
  grid-template-columns: 92px 1fr;
  align-items: center;
  gap: 8px;
  margin-top: 4px;
}

.label {
  color: var(--dim);
  font: 10px/1.5 var(--mono);
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

/* Spelled-out choices in a hairline frame, the picked one lit, like the level switch. */
.choices {
  display: flex;
  flex-wrap: wrap;
  gap: 2px;
  padding: 2px;
  border: 1px solid var(--line);
  border-radius: 3px;
  background: rgb(8 11 22 / 0.55);
}

.choices button {
  flex: 1;
  padding: 5px 4px;
  border-radius: 2px;
  background: none;
  color: var(--faint);
  font: 9.5px var(--mono);
  letter-spacing: 0.04em;
  text-transform: uppercase;
  white-space: nowrap;
  transition:
    color 300ms,
    background-color 300ms;
}

.choices button:hover {
  color: var(--dim);
}

.choices button[aria-checked='true'] {
  background: rgb(220 228 255 / 0.08);
  box-shadow: inset 0 -1px 0 #cfe0ff;
  color: var(--starlight);
}

.choices button:focus-visible {
  outline-offset: -2px;
}

.note {
  margin: 6px 0 0;
  color: var(--faint);
  font-size: 12px;
  line-height: 1.45;
}

@media (max-width: 400px) {
  .row {
    grid-template-columns: 1fr;
    gap: 2px;
  }
}
</style>
